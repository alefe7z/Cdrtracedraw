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


def _linux_readonly():
    """Restrict native writes for in-memory jobs, including code in extension modules."""
    import ctypes as ct
    import errno
    import os
    class Arg(ct.Structure):
        _fields_=[("arg",ct.c_uint),("op",ct.c_int),("mask",ct.c_uint64),("value",ct.c_uint64)]
    lib=ct.CDLL("libseccomp.so.2")
    lib.seccomp_init.argtypes=[ct.c_uint32]
    lib.seccomp_init.restype=ct.c_void_p
    lib.seccomp_syscall_resolve_name.argtypes=[ct.c_char_p]
    lib.seccomp_rule_add_array.argtypes=[ct.c_void_p,ct.c_uint32,ct.c_int,ct.c_uint,ct.POINTER(Arg)]
    lib.seccomp_load.argtypes=[ct.c_void_p]
    lib.seccomp_release.argtypes=[ct.c_void_p]
    policy=lib.seccomp_init(0x7fff0000)
    if not policy:
        raise RuntimeError("Cannot initialize read-only filter")
    def deny(call,arg=None):
        nr=lib.seccomp_syscall_resolve_name(call.encode())
        if nr>=0 and lib.seccomp_rule_add_array(policy,0x50000|errno.EPERM,nr,
                int(arg is not None),ct.byref(arg) if arg is not None else None):
            raise RuntimeError("Cannot restrict "+call)
    try:
        for call in ("creat","openat2","truncate","ftruncate","unlink","unlinkat","rmdir",
                     "mkdir","mkdirat","link","linkat","symlink","symlinkat","rename",
                     "renameat","renameat2","chmod","fchmod","fchmodat","mknod","mknodat",
                     "execve","execveat","io_uring_setup"):
            deny(call)
        for call,position in (("open",1),("openat",2)):
            for bit in (os.O_WRONLY,os.O_RDWR,os.O_CREAT,os.O_TRUNC,os.O_APPEND):
                deny(call,Arg(position,7,bit,bit))
        if lib.seccomp_load(policy):
            raise RuntimeError("Cannot load read-only filter")
    finally:
        lib.seccomp_release(policy)


def _mac_profile(folder):
    import ctypes as ct
    import json
    lib=ct.CDLL("/usr/lib/libsandbox.1.dylib")
    lib.sandbox_init.argtypes=[ct.c_char_p,ct.c_uint64,ct.POINTER(ct.c_char_p)]
    profile='(version 1)(allow default)(deny network*)(deny file-write*)(allow file-write* (literal "/dev/null"))'
    if folder:
        profile+='(allow file-write* (subpath '+json.dumps(folder)+'))'
    else:
        profile+='(deny process-exec)'
    error=ct.c_char_p()
    if lib.sandbox_init(profile.encode(),0,ct.byref(error)):
        raise RuntimeError(error.value or "Cannot apply macOS worker profile")


def restrict_worker():
    import os
    sys.dont_write_bytecode=True
    folder=None
    if globals().get("ALLOW_TEMP",False):
        import atexit
        import tempfile
        temp=tempfile.TemporaryDirectory(prefix="cd-font-")
        atexit.register(temp.cleanup)
        folder=os.path.realpath(temp.name)
        tempfile.tempdir=folder
        for key in ("TMP","TEMP","TMPDIR","XDG_CACHE_HOME"):
            os.environ[key]=folder
    if sys.platform=="darwin":
        _mac_profile(folder)

    if sys.platform.startswith("linux"):
        if _linux_filter() and not folder:
            _linux_readonly()
        import resource
        for kind,limit in [(resource.RLIMIT_CPU,150),(resource.RLIMIT_AS,1536*1024**2),
                           (resource.RLIMIT_FSIZE,128*1024**2),(resource.RLIMIT_CORE,0)]:
            soft,hard=resource.getrlimit(kind)
            resource.setrlimit(kind,(min(v for v in (soft,hard,limit) if v>=0),hard))

    elif sys.platform=="win32":
        _windows_job()

    def permitted(path):
        if isinstance(path,int):
            return True
        path=os.path.normcase(os.path.realpath(os.fsdecode(path)))
        return path==os.path.normcase(os.path.realpath(os.devnull)) or (
            folder and (path==os.path.normcase(folder) or path.startswith(os.path.normcase(folder)+os.sep)))

    def guard(event,args):
        if event=="open" and args[2] & (os.O_WRONLY|os.O_RDWR|os.O_CREAT|os.O_TRUNC|os.O_APPEND):
            if not permitted(args[0]):
                raise PermissionError("Conversion is read-only outside its private workspace")
        if event in {"os.mkdir","os.rmdir","os.remove","os.chmod","os.truncate"}:
            if not permitted(args[0]) and not (folder and isinstance(args[-1],int) and args[-1]>=0):
                raise PermissionError("Conversion cannot modify this path")
        if event in {"os.link","os.symlink","os.rename"} and not all(permitted(v) for v in args[:2]):
            raise PermissionError("Conversion cannot move this file")
        if event.startswith("winreg.") and event in {"winreg.CreateKey","winreg.DeleteKey","winreg.DeleteValue","winreg.SetValue"}:
            raise PermissionError("Conversion cannot modify the registry")
        if event=="subprocess.Popen" and not folder:
            raise PermissionError("Conversion cannot start another program")
        if event in {"socket.connect","socket.bind","socket.getaddrinfo","socket.sendto",
                     "os.system","os.exec","os.posix_spawn","os.fork","os.startfile"}:
            raise PermissionError("Offline font worker")
    sys.addaudithook(guard)


restrict_worker()
