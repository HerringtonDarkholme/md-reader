/* The C provider of md-reader's `term.Terminal` host trait (src/term/mod.hd):
 * raw mode, the alternate screen, window size and resize, and key input,
 * on /dev/tty so that standard input may still be a pipe.
 *
 * Build: `hd run build` (tasks/build.hd writes native/<triple>/libleaf_term.*).
 *
 * `read` returns at once; a reader thread waits for input with poll() and
 * completes the call's token. `destroy`, which the host calls however the
 * program ends, restores the terminal; so does a handler for SIGTERM,
 * SIGHUP and SIGQUIT. */

#include <errno.h>
#include <fcntl.h>
#include <sys/select.h>
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <termios.h>
#include <unistd.h>

#include "md-reader.h"

#define ENTER_SCREEN "\x1b[?1049h\x1b[?25l\x1b[H\x1b[2J"
#define LEAVE_SCREEN "\x1b[?25h\x1b[?1049l"
#define MOUSE_ON "\x1b[?1000h\x1b[?1006h"
#define MOUSE_OFF "\x1b[?1000l\x1b[?1006l"

typedef struct Term {
    int fd;              /* /dev/tty, or -1 */
    int wake[2];         /* wakes the reader thread out of poll() */
    struct termios saved;
    int screen_on;
    int mouse_on;
    pthread_t thread;
    pthread_mutex_t mu;
    pthread_cond_t cv;
    hd_token pending;    /* the read call being served, or NULL */
    int timeout_ms;
    int cancelled;
    int stop;
} Term;

static atomic_int g_resized;
static Term *g_term; /* for the signal handler */
static struct sigaction g_old_winch, g_old_term, g_old_hup, g_old_quit;

static void write_all(int fd, const char *s, size_t n) {
    while (n > 0) {
        ssize_t w = write(fd, s, n);
        if (w < 0) {
            if (errno == EINTR) continue;
            return;
        }
        s += w;
        n -= (size_t)w;
    }
}

static int out_fd(Term *t) { return t->fd >= 0 ? t->fd : STDOUT_FILENO; }

/* Async-signal-safe: write() and tcsetattr() only. */
static void restore_terminal(Term *t) {
    if (!t || !t->screen_on) return;
    if (t->mouse_on) write_all(out_fd(t), MOUSE_OFF, sizeof MOUSE_OFF - 1);
    write_all(out_fd(t), LEAVE_SCREEN, sizeof LEAVE_SCREEN - 1);
    if (t->fd >= 0) tcsetattr(t->fd, TCSANOW, &t->saved);
    t->screen_on = 0;
    t->mouse_on = 0;
}

static void on_winch(int sig) {
    (void)sig;
    atomic_store(&g_resized, 1);
}

static void on_fatal(int sig) {
    restore_terminal(g_term);
    signal(sig, SIG_DFL);
    raise(sig);
}

static void *reader(void *arg) {
    Term *t = arg;
    unsigned char buf[4096];
    for (;;) {
        pthread_mutex_lock(&t->mu);
        while (!t->pending && !t->stop) pthread_cond_wait(&t->cv, &t->mu);
        if (t->stop) {
            pthread_mutex_unlock(&t->mu);
            return NULL;
        }
        hd_token token = t->pending;
        int timeout = t->timeout_ms;
        pthread_mutex_unlock(&t->mu);

        /* select(), not poll(): macOS's poll() reports a terminal device
         * such as /dev/tty as invalid instead of waiting on it. */
        fd_set fds;
        FD_ZERO(&fds);
        FD_SET(t->wake[0], &fds);
        int top = t->wake[0];
        if (t->fd >= 0) {
            FD_SET(t->fd, &fds);
            if (t->fd > top) top = t->fd;
        }
        struct timeval tv = {.tv_sec = timeout / 1000, .tv_usec = (timeout % 1000) * 1000};
        ssize_t got = 0;
        int ready = select(top + 1, &fds, NULL, NULL, timeout < 0 ? NULL : &tv);
        if (ready > 0) {
            if (FD_ISSET(t->wake[0], &fds)) {
                char drain[64];
                (void)!read(t->wake[0], drain, sizeof drain);
            }
            if (t->fd >= 0 && FD_ISSET(t->fd, &fds)) {
                got = read(t->fd, buf, sizeof buf);
                if (got < 0) got = 0;
            }
        }

        pthread_mutex_lock(&t->mu);
        if (t->pending == token) {
            if (!t->cancelled) hd_complete_bytes(token, buf, (size_t)got);
            t->pending = NULL;
            t->cancelled = 0;
            pthread_cond_broadcast(&t->cv);
        }
        pthread_mutex_unlock(&t->mu);
    }
}

static void *create(void) {
    Term *t = calloc(1, sizeof *t);
    if (!t) return NULL;
    t->fd = open("/dev/tty", O_RDWR | O_NOCTTY | O_CLOEXEC);
    if (pipe(t->wake) != 0) t->wake[0] = t->wake[1] = -1;
    pthread_mutex_init(&t->mu, NULL);
    pthread_cond_init(&t->cv, NULL);
    pthread_create(&t->thread, NULL, reader, t);
    g_term = t;

    struct sigaction sa;
    memset(&sa, 0, sizeof sa);
    sigemptyset(&sa.sa_mask);
    sa.sa_flags = SA_RESTART;
    sa.sa_handler = on_winch;
    sigaction(SIGWINCH, &sa, &g_old_winch);
    sa.sa_handler = on_fatal;
    sigaction(SIGTERM, &sa, &g_old_term);
    sigaction(SIGHUP, &sa, &g_old_hup);
    sigaction(SIGQUIT, &sa, &g_old_quit);
    return t;
}

static void destroy(void *self) {
    Term *t = self;
    if (!t) return;
    restore_terminal(t);
    pthread_mutex_lock(&t->mu);
    t->stop = 1;
    pthread_cond_broadcast(&t->cv);
    pthread_mutex_unlock(&t->mu);
    if (t->wake[1] >= 0) write_all(t->wake[1], "x", 1);
    pthread_join(t->thread, NULL);
    sigaction(SIGWINCH, &g_old_winch, NULL);
    sigaction(SIGTERM, &g_old_term, NULL);
    sigaction(SIGHUP, &g_old_hup, NULL);
    sigaction(SIGQUIT, &g_old_quit, NULL);
    if (g_term == t) g_term = NULL;
    if (t->wake[0] >= 0) close(t->wake[0]);
    if (t->wake[1] >= 0) close(t->wake[1]);
    if (t->fd >= 0) close(t->fd);
    pthread_mutex_destroy(&t->mu);
    pthread_cond_destroy(&t->cv);
    free(t);
}

static bool is_tty(void *self, int32_t fd) {
    (void)self;
    return isatty(fd) == 1;
}

static int64_t size(void *self) {
    Term *t = self;
    struct winsize ws;
    int fd = t && t->fd >= 0 ? t->fd : STDOUT_FILENO;
    if (ioctl(fd, TIOCGWINSZ, &ws) != 0 || ws.ws_col == 0) return -1;
    return ((int64_t)ws.ws_col << 32) | (int64_t)ws.ws_row;
}

static bool resized(void *self) {
    (void)self;
    return atomic_exchange(&g_resized, 0) != 0;
}

static bool screen(void *self, bool on, bool mouse) {
    Term *t = self;
    if (!t || t->fd < 0) return false;
    if (on) {
        if (!t->screen_on) {
            if (tcgetattr(t->fd, &t->saved) != 0) return false;
            struct termios raw = t->saved;
            cfmakeraw(&raw);
            raw.c_cc[VMIN] = 1;
            raw.c_cc[VTIME] = 0;
            if (tcsetattr(t->fd, TCSANOW, &raw) != 0) return false;
            write_all(t->fd, ENTER_SCREEN, sizeof ENTER_SCREEN - 1);
            t->screen_on = 1;
        }
        if (mouse && !t->mouse_on) write_all(t->fd, MOUSE_ON, sizeof MOUSE_ON - 1);
        if (!mouse && t->mouse_on) write_all(t->fd, MOUSE_OFF, sizeof MOUSE_OFF - 1);
        t->mouse_on = mouse;
        return true;
    }
    restore_terminal(t);
    return true;
}

static bool write_text(void *self, const uint8_t *text, size_t len) {
    Term *t = self;
    write_all(t ? out_fd(t) : STDOUT_FILENO, (const char *)text, len);
    return true;
}

static void read_bytes(void *self, hd_token token, int32_t timeout_ms) {
    Term *t = self;
    if (!t) {
        hd_complete_bytes(token, NULL, 0);
        return;
    }
    pthread_mutex_lock(&t->mu);
    t->pending = token;
    t->timeout_ms = timeout_ms;
    t->cancelled = 0;
    pthread_cond_broadcast(&t->cv);
    pthread_mutex_unlock(&t->mu);
}

static void read_abort(void *self, hd_token token, bool completed) {
    (void)completed;
    Term *t = self;
    if (!t) return;
    pthread_mutex_lock(&t->mu);
    if (t->pending == token) {
        t->cancelled = 1;
        if (t->wake[1] >= 0) write_all(t->wake[1], "x", 1);
        while (t->pending == token) pthread_cond_wait(&t->cv, &t->mu);
    }
    pthread_mutex_unlock(&t->mu);
}

static const hd_Terminal TABLE = {
    .abi_version = HD_HOST_ABI_VERSION,
    .contract_hash = HD_CONTRACT_HASH_leaf_term_Terminal,
    .create = create,
    .destroy = destroy,
    .is_tty = is_tty,
    .size = size,
    .resized = resized,
    .screen = screen,
    .write = write_text,
    .read = read_bytes,
    .read_abort = read_abort,
};

const hd_Terminal *leaf_term_Terminal(void) { return &TABLE; }
