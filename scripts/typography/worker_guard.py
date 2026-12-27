"""Resource limits for the isolated Python conversion worker, not a full OS sandbox."""
import sys


def restrict_worker():
    if sys.platform.startswith("linux"):
        import resource
        for kind,limit in [(resource.RLIMIT_CPU,150),(resource.RLIMIT_AS,1536*1024**2),
                           (resource.RLIMIT_FSIZE,128*1024**2),(resource.RLIMIT_CORE,0)]:
            soft,hard=resource.getrlimit(kind)
            resource.setrlimit(kind,(min(v for v in (soft,hard,limit) if v>=0),hard))

    def guard(event,args):
        if event in {"socket.connect","socket.bind","socket.getaddrinfo","socket.sendto",
                     "os.system","os.exec","os.posix_spawn","os.fork","os.startfile"}:
            raise PermissionError("Offline font worker")
    sys.addaudithook(guard)


restrict_worker()
