"""Minimal per-user writer. Only receives a static Studio TTF after confirmation."""
from pathlib import Path
import struct

LIMIT=64*1024**2


def validate_generated(data):
    if not 12<=len(data)<=LIMIT or data[:4]!=b"\0\1\0\0":
        raise ValueError("Expected a static TrueType font")
    count=struct.unpack_from(">H",data,4)[0]
    start=12+16*count
    if count>32 or start>len(data):
        raise ValueError("Invalid directory")
    tables={}
    spans=[]
    for tag,check,off,size in struct.iter_unpack(">4sIII",data[12:start]):
        if tag in tables or off%4 or off<start or off+size>len(data):
            raise ValueError("Invalid table bounds")
        tables[tag]=data[off:off+size]
        spans.append((off,off+size))
    spans.sort()
    if any(a[1]>b[0] for a,b in zip(spans,spans[1:])):
        raise ValueError("Overlapping tables")
    required=set(b"head hhea maxp OS/2 hmtx cmap prep loca glyf name post".split())
    if not required<=tables.keys() or tables.keys()-required-set(b"GPOS GSUB GDEF BASE".split()):
        raise ValueError("Unexpected Studio table set")
    if tables[b"prep"]!=bytes.fromhex("b8 01 ff 85 b0 04 8d"):
        raise ValueError("Unexpected preparation program")
    if len(tables[b"maxp"])<32 or len(tables[b"head"])<54:
        raise ValueError("Incomplete TrueType header")
    count=struct.unpack_from(">H",tables[b"maxp"],4)[0]
    long=struct.unpack_from(">h",tables[b"head"],50)[0]
    if long not in (0,1) or not 1<=count<=8200:
        raise ValueError("Invalid glyph header")
    fmt=">I" if long else ">H"
    locations=[v*(1 if long else 2) for v, in struct.iter_unpack(fmt,tables[b"loca"])]
    glyf=tables[b"glyf"]
    if len(locations)!=count+1 or locations[0]!=0 or locations[-1]>len(glyf):
        raise ValueError("Invalid glyph offsets")
    for a,b in zip(locations,locations[1:]):
        if a==b:
            continue
        if b-a<12:
            raise ValueError("Invalid glyph")
        contours=struct.unpack_from(">h",glyf,a)[0]
        pos=a+10+2*contours
        if contours<1 or pos+2>b:
            raise ValueError("Unexpected composite or empty glyph")
        points,length=struct.unpack_from(">HH",glyf,pos-2)
        if length%5 or length>630 or pos+2+length>b:
            raise ValueError("Unexpected instructions")
        for axis,push,index,move in struct.iter_unpack(">BBHB",glyf[pos+2:pos+2+length]):
            if axis not in (0,1) or push!=0xb8 or move!=0x2f or index>points or index>32767:
                raise ValueError("Invalid Studio point hint")


def installation_key(data):
    """Ignore only head timestamps and the two checksums they affect."""
    import hashlib
    if len(data)<12:
        raise ValueError("Invalid font header")
    count=struct.unpack_from(">H",data,4)[0]
    if count>32 or 12+count*16>len(data):
        raise ValueError("Invalid directory")
    for pos in range(12,12+count*16,16):
        tag,_,offset,size=struct.unpack_from(">4sIII",data,pos)
        if tag!=b"head":
            continue
        if size<54 or offset<12+count*16 or offset+size>len(data):
            raise ValueError("Invalid head table")
        view=memoryview(data)
        digest=hashlib.sha256()
        digest.update(view[:pos+4])
        digest.update(view[pos+8:offset+8])
        digest.update(view[offset+12:offset+20])
        digest.update(view[offset+36:])
        return digest.digest()
    raise ValueError("Missing head table")


def install_user(data):
    """Install a newly generated TTF for this user only. Never overwrite."""
    import os
    import sys
    validate_generated(data)
    key_id=installation_key(data)
    name = "CDStudio-" + key_id.hex()[:20] + ".ttf"
    if sys.platform.startswith("linux"):
        directory = Path.home()/".local/share/fonts"
    elif sys.platform=="darwin":
        directory = Path.home()/"Library/Fonts"
    elif sys.platform=="win32":
        directory = Path(os.environ["LOCALAPPDATA"])/"Microsoft/Windows/Fonts"
    else:
        raise ValueError("Unsupported operating system")
    directory.mkdir(parents=True, exist_ok=True)
    path = directory/name
    # Earlier builds named fonts using the entire file, including the timestamp.
    for candidate in directory.glob("CDStudio-*.ttf"):
        if candidate==path or candidate.is_symlink() or not candidate.is_file():
            continue
        try:
            if candidate.stat().st_size!=len(data):
                continue
            with candidate.open("rb") as src:
                existing=installation_key(src.read(len(data)+1))
        except (FileNotFoundError,ValueError):
            continue
        if existing==key_id:
            raise FileExistsError("Already installed: "+str(candidate))
    out=path.open("xb")
    try:
        with out:
            out.write(data)
    except OSError:
        path.unlink(missing_ok=True)
        raise
    if sys.platform=="win32":
        import winreg
        try:
            with winreg.CreateKey(winreg.HKEY_CURRENT_USER,r"Software\Microsoft\Windows NT\CurrentVersion\Fonts") as key:
                value=name+" (TrueType)"
                try:
                    winreg.QueryValueEx(key,value)
                except FileNotFoundError:
                    winreg.SetValueEx(key,value,0,winreg.REG_SZ,str(path))
                else:
                    raise FileExistsError("Registry entry already exists: "+value)
        except OSError:
            path.unlink()
            raise
    return b"CDOK"+str(path).encode()


if __name__=="__main__":
    import sys
    if sys.stdin.buffer.readline(16)!=b"{}\n":
        raise ValueError("Invalid installer request")
    sys.stdout.buffer.write(install_user(sys.stdin.buffer.read(LIMIT+1)))
