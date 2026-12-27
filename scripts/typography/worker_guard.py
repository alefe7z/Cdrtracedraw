"""Resource limits for the isolated Python conversion worker, not a full OS sandbox."""
import sys


def _linux_filter():
    import ctypes as ct
    import errno
    try:
        lib=ct.CDLL("libseccomp.so.2")
    except OSError:
        return False
    lib.seccomp_init.argtypes=[ct.c_uint32]
    lib.seccomp_init.restype=ct.c_void_p
    lib.seccomp_syscall_resolve_name.argtypes=[ct.c_char_p]
    lib.seccomp_rule_add.argtypes=[ct.c_void_p,ct.c_uint32,ct.c_int,ct.c_uint]
    lib.seccomp_load.argtypes=[ct.c_void_p]
    lib.seccomp_release.argtypes=[ct.c_void_p]
    policy=lib.seccomp_init(0x7fff0000)
    if not policy:
        raise RuntimeError("seccomp_init failed")
    try:
        for call in ("socket","socketpair","connect","bind","listen","accept","accept4",
                     "ptrace","process_vm_writev","process_vm_readv","mount","unshare"):
            nr=lib.seccomp_syscall_resolve_name(call.encode())
            if nr>=0 and lib.seccomp_rule_add(policy,0x50000|errno.EPERM,nr,0):
                raise RuntimeError("seccomp rule failed")
        if lib.seccomp_load(policy):
            raise RuntimeError("seccomp_load failed")
    finally:
        lib.seccomp_release(policy)
    return True


def _windows_job():
    import ctypes as ct
    from ctypes import wintypes as wt
    class Limits(ct.Structure):
        _fields_=[("process_time",ct.c_int64),("job_time",ct.c_int64),
                  ("flags",wt.DWORD),("min_ws",ct.c_size_t),("max_ws",ct.c_size_t),
                  ("processes",wt.DWORD),("affinity",ct.c_size_t),
                  ("priority",wt.DWORD),("scheduling",wt.DWORD)]
    class Extended(ct.Structure):
        _fields_=[("basic",Limits),("io",ct.c_uint64*6),
                  ("process_memory",ct.c_size_t),("job_memory",ct.c_size_t),
                  ("peak_process",ct.c_size_t),("peak_job",ct.c_size_t)]
    kernel=ct.WinDLL("kernel32",use_last_error=True)
    create=kernel.CreateJobObjectW
    create.argtypes=[ct.c_void_p,wt.LPCWSTR]
    create.restype=wt.HANDLE
    configure=kernel.SetInformationJobObject
    configure.argtypes=[wt.HANDLE,ct.c_int,ct.c_void_p,wt.DWORD]
    assign=kernel.AssignProcessToJobObject
    assign.argtypes=[wt.HANDLE,wt.HANDLE]
    job=create(None,None)
    limits=Extended()
    # Active process count, process memory, job memory and kill children on close.
    limits.basic.flags=0x8|0x100|0x200|0x2000
    limits.basic.processes=16
    limits.process_memory=1536*1024**2
    limits.job_memory=2048*1024**2
    if not job or not configure(job,9,ct.byref(limits),ct.sizeof(limits)) or not assign(job,wt.HANDLE(-1)):
        raise ct.WinError(ct.get_last_error())
    # The process owns this handle for its entire lifetime.
    return job


def restrict_worker():
    if sys.platform.startswith("linux"):
        _linux_filter()
        import resource
        for kind,limit in [(resource.RLIMIT_CPU,150),(resource.RLIMIT_AS,1536*1024**2),
                           (resource.RLIMIT_FSIZE,128*1024**2),(resource.RLIMIT_CORE,0)]:
            soft,hard=resource.getrlimit(kind)
            resource.setrlimit(kind,(min(v for v in (soft,hard,limit) if v>=0),hard))

    elif sys.platform=="win32":
        _windows_job()

    def guard(event,args):
        if event in {"socket.connect","socket.bind","socket.getaddrinfo","socket.sendto",
                     "os.system","os.exec","os.posix_spawn","os.fork","os.startfile"}:
            raise PermissionError("Offline font worker")
    sys.addaudithook(guard)


restrict_worker()
