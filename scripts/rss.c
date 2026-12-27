// Runs a program and writes two numbers in KB to file descriptor 3: its peak resident memory (RSS), and the peak
// of the part it allocated itself, which leaves out files that are mapped into memory.
// A process starts with its parent's peak, so measuring from Python would never show less than Python uses.
#define _GNU_SOURCE
#include <fcntl.h>
#include <spawn.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

extern char **environ;

int main(int argc, char **argv) {
    pid_t pid, done;
    int status;
    struct rusage usage;
    char text[256];
    if (argc < 2 || fcntl(3, F_SETFD, FD_CLOEXEC) || posix_spawnp(&pid, argv[1], NULL, NULL, argv + 1, environ)) return 127;
    snprintf(text, sizeof text, "/proc/%d/statm", pid);
    int statm = open(text, O_RDONLY | O_CLOEXEC);
    long own = 0, page = sysconf(_SC_PAGESIZE) / 1024;
    // The kernel keeps a peak of the total only, so the rest is read again and again.
    for (; (done = wait4(pid, &status, WNOHANG, &usage)) == 0; usleep(20)) {
        long total, resident, shared;
        ssize_t n = pread(statm, text, sizeof text - 1, 0);
        if (n <= 0) continue;
        text[n] = 0;
        if (sscanf(text, "%ld %ld %ld", &total, &resident, &shared) == 3 && (resident - shared) * page > own) own = (resident - shared) * page;
    }
    if (done != pid || statm < 0) return 127;
    dprintf(3, "%ld %ld", usage.ru_maxrss, own);
    return WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
}
