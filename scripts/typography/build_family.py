"""Build an original single-style alphabet from one outline SVG per code point."""
import argparse
import unicodedata
from io import BytesIO
from pathlib import Path
import re
from xml.etree import ElementTree as ET

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.qu2cuPen import Qu2CuPen
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path
from fontTools.ttLib import TTFont


def read_art(path):
    if path.stat().st_size > 2_000_000:
        raise ValueError(f"SVG exceeds 2 MB: {path}")
    raw = path.read_text(encoding="utf-8")
    if "<!" in raw:
        raise ValueError("Use a plain outline SVG without DTD or declarations")
    root = ET.fromstring(raw)
    tags = lambda e: e.tag.rsplit("}", 1)[-1]
    if tags(root) != "svg" or "transform" in root.attrib:
        raise ValueError("Use a plain SVG with viewBox")
    x, y, w, h = map(float, root.attrib["viewBox"].replace(",", " ").split())
    if not (0 < w <= 1e6 and 0 < h <= 1e6):
        raise ValueError("Invalid viewBox")
    paths = []
    for child in root:
        if tags(child) != "path" or len(child) or set(child.attrib) - {"d", "fill"}:
            raise ValueError("Flatten artwork to simple path elements first")
        if child.get("fill") == "none":
            raise ValueError("Convert strokes to closed outlines first")
        paths.append(child.attrib["d"])
    if not paths:
        raise ValueError(f"Missing outline in {path}")
    return x, y, w, h, paths


def check_program(code,points=None):
    """Check push boundaries, structured blocks and provable straight-line stack errors."""
    from fontTools.ttLib.tables.ttProgram import instructions
    ops={op+i:(name,pop,push) for op,name,bits,_,pop,push in instructions for i in range(1<<bits)}
    stack=[]
    blocks=[]
    peak=0
    index=0
    while index<len(code):
        op=code[index]
        index+=1
        if op in (64,65) or 176<=op<=191:
            if op in (64,65):
                if index==len(code):
                    raise ValueError("Missing TrueType push count")
                count=code[index]
                index+=1
            else:
                count=(op&7)+1
            size=2 if op==65 or op>=184 else 1
            if index+count*size>len(code):
                raise ValueError("Truncated TrueType push")
            if stack is not None:
                for i in range(index,index+count*size,size):
                    stack.append(int.from_bytes(code[i:i+size],"big",signed=size==2))
                peak=max(peak,len(stack))
            index+=count*size
            continue
        if op not in ops:
            raise ValueError("Unrecognized TrueType opcode")
        name,pop,push=ops[op]
        if name in ("FDEF","IDEF","IF"):
            blocks.append(name)
        elif name=="ELSE":
            if not blocks or blocks[-1]!="IF":
                raise ValueError("Unexpected ELSE")
            blocks[-1]="ELSE"
        elif name in ("EIF","ENDF"):
            expected=("IF","ELSE") if name=="EIF" else ("FDEF","IDEF")
            if not blocks or blocks.pop() not in expected:
                raise ValueError("Mismatched TrueType block")
        if name=="CLEAR":
            stack=[]
            continue
        if stack is None:
            continue
        if pop<0 or push<0:
            stack=None
            continue
        if len(stack)<pop:
            raise ValueError("Stack underflow at "+name)
        if name=="DIV" and stack[-1]==0:
            raise ValueError("TrueType division by zero")
        if name=="MDAP" and points is not None and stack[-1] is not None and not 0<=stack[-1]<points+4:
            raise ValueError("Point outside glyph")
        if name in ("IF","FDEF","IDEF","JROT","JROF","JMPR","CALL","LOOPCALL","ELSE","EIF","ENDF"):
            stack=None
            continue
        if pop:
            del stack[-pop:]
        stack.extend([None]*push)
        peak=max(peak,len(stack))
    if blocks:
        raise ValueError("Unclosed TrueType block")
    return peak


def edit_binary(raw,settings):
    """Edit a single table or instruction stream. Only return a copy, never install."""
    from fontTools.ttLib import newTable
    from fontTools.ttLib.tables.ttProgram import Program
    from fontTools.ttLib.tables.DefaultTable import DefaultTable
    tag=settings["tag"]
    assembly=settings.get("assembly",False)
    text=settings.get("content")
    face=TTFont(BytesIO(raw),fontNumber=settings.get("index",0),recalcTimestamp=False)
    if tag=="glyph" and assembly:
        character,=settings["chars"]
        name=face.getBestCmap()[ord(character)]
        obj=face["glyf"][name]
        if not obj.numberOfContours:
            raise ValueError("No contours")
    else:
        if not re.fullmatch(r"[ -~]{4}",tag) or tag=="DSIG":
            raise ValueError("Expected a four-character table tag")
        if assembly and tag not in ("fpgm","prep"):
            raise ValueError("Select glyph, prep or fpgm")
        if tag not in face and not assembly:
            raise ValueError("Table not present")
        if tag not in face:
            face[tag]=newTable(tag)
        obj=face[tag] if assembly else None
    if text is None:
        if assembly:
            program=getattr(obj,"program",None)
            value="\n".join(program.getAssembly()) if program else ""
        else:
            data=face.getTableData(tag)
            if len(data)>262144:
                raise ValueError("Table exceeds 256 KiB editor limit")
            value="\n".join(data[i:i+16].hex(" ") for i in range(0,len(data),16))
        return b"CDED"+value.encode("utf8")
    if len(text)>1048576:
        raise ValueError("1 MiB editing limit")
    if assembly:
        obj.program=Program()
        obj.program.fromAssembly(text)
        code=obj.program.getBytecode()
        if len(code)>65535:
            raise ValueError("Program too long")
        count=len(obj.coordinates) if tag=="glyph" and not obj.isComposite() else None
        peak=check_program(code,count)
        face["maxp"].maxStackElements=max(face["maxp"].maxStackElements,peak)
        if tag=="glyph":
            face["maxp"].maxSizeOfInstructions=max(face["maxp"].maxSizeOfInstructions,len(code))
    else:
        data=bytes.fromhex(text)
        if not data or len(data)>262144:
            raise ValueError("Invalid table size")
        if tag in ("fpgm","prep"):
            check_program(data)
        table=DefaultTable(tag)
        table.data=data
        face[tag]=table
    if "DSIG" in face:
        del face["DSIG"]
    face.flavor=None
    output=BytesIO()
    face.save(output)
    output.seek(0)
    with TTFont(output) as check:
        check.getBestCmap()
        if assembly:
            target=check["glyf"][name] if tag=="glyph" else check[tag]
            if getattr(target,"program",Program()).getBytecode()!=code:
                raise ValueError("Instruction stream changed")
        else:
            check[tag]
            if tag!="head" and check.getTableData(tag)!=data:
                raise ValueError("Table changed during serialization")
    return output.getvalue()


def arabic_ligatures(cmap, forms):
    # HarfBuzz applies rlig after init/medi/fina. Never guess a joining
    # state when a missing lam form would make both inputs identical.
    lam = 0x644
    if lam not in cmap:
        return []
    initial = forms.get((lam, "init"), cmap[lam])
    medial = forms.get((lam, "medi"), cmap[lam])
    rules = []
    for alef, isolated in [(0x622, 0xfef5), (0x623, 0xfef7),
                           (0x625, 0xfef9), (0x627, 0xfefb)]:
        if alef not in cmap:
            continue
        last = forms.get((alef, "fina"), cmap[alef])
        for first, target in [(initial, isolated), (medial, isolated + 1)]:
            if target in cmap and (initial != medial or target == isolated):
                rules.append(f"sub {first} {last} by {cmap[target]};")
    return rules


def mark_side(c):
    kind = unicodedata.combining(c)
    if kind in (27,28,30,31,33,34,35,228,230,232,234):
        return "above"
    if kind in (29,32,200,202,218,220,222,233):
        return "below"
    return None


def anchor_at(glyph, key, x, y):
    anchors = glyph.get("anchors", {})
    if not isinstance(anchors, dict):
        raise ValueError("Invalid anchor map")
    if key not in anchors:
        return x, y
    point = anchors[key]
    if (not isinstance(point, list) or len(point) != 2 or
            any(type(v) is not int or not -32768 <= v <= 32767 for v in point)):
        raise ValueError("Invalid anchor coordinates")
    return point


def visual_features(project, cmap):
    """Emit only trusted tags and cmap names, never user-entered feature code."""
    entries = project.get("substitutions", [])
    if not isinstance(entries, list) or len(entries) > 512:
        raise ValueError("Too many OpenType rules")
    groups, components, seen = {}, {}, set()
    legacy = {item.partition("=")[0] for item in project["liga"].split()}

    def names(text):
        return " ".join(cmap[ord(c)] for c in text)

    for rule in entries:
        tag, left, src, right, dest = (rule[k] for k in ("tag","left","src","right","dest"))
        if not all(isinstance(v, str) and len(v) <= 12 for v in (tag,left,src,right,dest)):
            raise ValueError("Invalid OpenType fields")
        if (len(dest) != 1 or not src or src == dest or
                any(c not in project["glyphs"] for c in left+src+right+dest)):
            raise ValueError("Invalid substitution or missing glyph")
        key = (tag,left,src,right)
        if key in seen or (tag == "liga" and src in legacy):
            raise ValueError("Duplicate OpenType rule")
        seen.add(key)
        if tag == "calt" and len(src) == 1 and (left or right):
            row = f"sub {names(left)} {names(src)}' {names(right)} by {names(dest)};"
        elif left or right:
            raise ValueError("Unexpected context")
        elif tag == "liga" and 2 <= len(src) <= 12:
            rtl = rule.get("rtl", False)
            layout = (len(src),rtl)
            if type(rtl) is not bool or mark_side(dest) or 0xfef5 <= ord(dest) <= 0xfefc:
                raise ValueError("Invalid ligature target")
            if components.setdefault(dest,layout) != layout:
                raise ValueError("Inconsistent ligature components")
            row = f"sub {names(src)} by {names(dest)};"
        elif re.fullmatch(r"ss(?:0[1-9]|1[0-9]|20)",tag) and len(src)==1:
            row = f"sub {names(src)} by {names(dest)};"
        else:
            raise ValueError("Invalid OpenType feature")
        groups.setdefault(tag,[]).append((len(left+src+right),row))
    features = []
    for tag, rows in groups.items():
        body = " ".join(row for _,row in sorted(rows,key=lambda pair:-pair[0]))
        if tag == "liga" and project.get("auto_layout"):
            body = "lookupflag IgnoreMarks; " + body
        features.append(f"feature {tag} {{ {body} }} {tag};")
    return " ".join(features), components


def automatic_layout(project,cmap,widths,components):
    import unicodedata as ud
    classes={}
    marks=[]
    definitions=[]
    substitutions={}
    forms={}
    bases=[]
    ligatures=[]
    for c,g in project["glyphs"].items():
        name=cmap[ord(c)]
        side=mark_side(c)
        if side:
            # A nonspacing mark's origin may be outside its ink bounds.
            _,_,w,h=g["bounds"]
            center=g["left"]+round(w*g["height"]/h/2)
            marks.append((name,g,side,center))
            classes[side]=True
            anchor=g["baseline"]+(0 if side=="above" else g["height"])
            attach,anchor=anchor_at(g,"attach",center,anchor)
            definitions.append(f"markClass {name} <anchor {attach} {anchor}> @MC_{side};")
        elif 0xfef5 <= ord(c) <= 0xfefc:
            ligatures.append((name,g,2,True))
        elif c in components:
            ligatures.append((name,g,*components[c]))
        elif ud.category(c).startswith("L"):
            bases.append((name,g))
        parts=ud.decomposition(c).split()
        if len(parts)==2 and parts[0] in ("<initial>","<medial>","<final>","<isolated>"):
            cp=int(parts[1],16)
            if cp in cmap:
                tag={"<initial>":"init","<medial>":"medi","<final>":"fina","<isolated>":"isol"}[parts[0]]
                forms[cp,tag]=name
                substitutions.setdefault(tag,[]).append(f"sub {cmap[cp]} by {name};")
    required=arabic_ligatures(cmap,forms)
    if classes and (bases or ligatures):
        definitions.append("feature mark {")
        for name,g in bases:
            row="pos base "+name
            for side in classes:
                y=g["baseline"]+(g["height"]+30 if side=="above" else -30)
                x,y=anchor_at(g,side,widths[name][0]//2,y)
                row+=f" <anchor {x} {y}> mark @MC_{side}"
            definitions.append(row+";")
        for name,g,count,rtl in ligatures:
            # Component order follows the input sequence.
            records=[]
            for i in range(count):
                slot = count-1-i if rtl else i
                x=widths[name][0]*(2*slot+1)//(2*count)
                component=[]
                for side in classes:
                    y=g["baseline"]+(g["height"]+30 if side=="above" else -30)
                    key=side if i == 0 else side+str(i+1)
                    ax,y=anchor_at(g,key,x,y)
                    component.append(f"<anchor {ax} {y}> mark @MC_{side}")
                records.append(" ".join(component))
            definitions.append(f"pos ligature {name} "+" ligComponent ".join(records)+";")
        definitions.append("} mark;")
        definitions.append("feature mkmk {")
        for name,g,side,center in marks:
            y=g["baseline"]+(g["height"]+30 if side=="above" else -30)
            x,y=anchor_at(g,side,center,y)
            definitions.append(f"pos mark {name} <anchor {x} {y}> mark @MC_{side};")
        definitions.append("} mkmk;")
    for tag,rows in substitutions.items():
        definitions.append(f"feature {tag} {{ {' '.join(rows)} }} {tag};")
    if required:
        definitions.append("feature rlig { lookupflag IgnoreMarks; "+" ".join(required)+" } rlig;")
    return " ".join(definitions)


def compile_face(family, art, cff, project=None):
    project = project or {}
    fb = FontBuilder(1000, isTTF=not cff)
    cmap = {32: "space", **{cp: f"u{cp:05X}" for cp in sorted(art)}}
    if project:
        cmap[160]="uni00A0"
        if "\u200d" in project.get("liga",""):
            cmap[8205]="uni200D"
    order = [".notdef", *cmap.values()]
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(cmap)
    glyphs, widths = {}, {}
    for cp, name in [(None, ".notdef"), *cmap.items()]:
        if cp is None:
            width, transform = 600, (1, 0, 0, 1, 0, 0)
            paths = ["M50 0V700H550V0ZM100 50H500V650H100Z"]
        elif cp in (32,160,8205):
            width, transform, paths = 0 if cp==8205 else 300, (1, 0, 0, 1, 0, 0), []
        else:
            x, y, w, h, paths = art[cp]
            metrics = project.get("glyphs", {}).get(chr(cp), {})
            scale = metrics.get("height", 700) / h
            left = metrics.get("left", 50)
            right = metrics.get("right", 50)
            baseline = metrics.get("baseline", 0)
            width = round(w * scale) + left + right
            if project.get("auto_layout") and mark_side(chr(cp)) and unicodedata.category(chr(cp)) == "Mn":
                if w * scale > 16000 or abs(width) > 16000:
                    raise ValueError("ViewBox too wide")
                width = 0
            elif not 0 < width <= 16000:
                raise ValueError("ViewBox too wide")
            transform = (scale, 0, 0, -scale, left - scale*x, baseline + scale*(y+h))
        widths[name] = (width, 0 if cp in (32,160,8205) else (50 if cp is None else left))
        if cff:
            target = T2CharStringPen(width, None)
            pen = Qu2CuPen(target, max_err=0.5, all_cubic=True)
        else:
            target = TTGlyphPen(None)
            pen = Cu2QuPen(target, max_err=0.5, reverse_direction=True)
        for d in paths:
            parse_path(d, TransformPen(pen, transform))
        glyphs[name] = target.getCharString() if cff else target.glyph()
    ps = family.replace(" ", "") + "-Regular"
    if cff:
        fb.setupCFF(ps, {"FullName": family + " Regular", "FamilyName": family,
                         "Weight": "Regular"}, glyphs, {})
    else:
        fb.setupGlyf(glyphs)
    fb.setupHorizontalMetrics(widths)
    fb.setupHorizontalHeader(ascent=800, descent=-200)
    fb.setupNameTable({"familyName": family, "styleName": "Regular",
                       "fullName": family + " Regular", "psName": ps,
                       "uniqueFontIdentifier": ps + "-1.000", "version": "Version 1.000"})
    fb.setupOS2(sTypoAscender=800, sTypoDescender=-200, usWinAscent=800,
                usWinDescent=200, sCapHeight=700)
    fb.setupPost()
    if project:
        from fontTools.ttLib import newTable
        fb.font["name"].names=[n for n in fb.font["name"].names if n.platformID!=1]
        fb.font["OS/2"].recalcCodePageRanges(fb.font)
        if not cff:
            from fontTools.ttLib.tables.ttProgram import Program
            prep=newTable("prep")
            prep.program=Program()
            prep.program.fromAssembly(["PUSHW[ ]","511","SCANCTRL[ ]","PUSHB[ ]","4","SCANTYPE[ ]"])
            fb.font["prep"]=prep
            fb.font["maxp"].maxStackElements=1
        from fontTools.feaLib.builder import addOpenTypeFeatures
        for key, number in [("author", 9), ("license", 13)]:
            if project[key]:
                fb.font["name"].setName(project[key], number, 3, 1, 1033)
        fb.font["OS/2"].usWinAscent = max(800, max(g["height"] + g["baseline"] for g in project["glyphs"].values()))
        fb.font["OS/2"].usWinDescent = max(0, -min(g["baseline"] for g in project["glyphs"].values()))
        rules = []
        for item in project["kern"].split():
            pair, amount = item.split("=")
            if len(pair) != 2 or not -2000 <= int(amount) <= 2000:
                raise ValueError("AV=-80")
            rules.append(f"pos {cmap[ord(pair[0])]} {cmap[ord(pair[1])]} {int(amount)};")
        def group(chars):
            if not 1 <= len(chars) <= 128 or len(set(chars)) != len(chars):
                raise ValueError("Invalid class")
            return "["+" ".join(cmap[ord(c)] for c in chars)+"]"
        for item in project.get("classes","").split():
            groups,amount=item.split("=")
            left,right=groups.split("/")
            if not -2000<=int(amount)<=2000:
                raise ValueError("Class adjustment outside range")
            rules.append(f"pos {group(left)} {group(right)} {int(amount)};")
        alternates=[]
        for item in project.get("alternates","").split():
            base,choices=item.split("=")
            alternates.append("sub "+cmap[ord(base)]+" from "+group(choices)+";")
        liga = []

        for item in project["liga"].split():
            seq, dest = item.split("=")
            if not 2 <= len(seq) <= 12:
                raise ValueError("fi=ﬁ")
            names = " ".join(cmap[ord(c)] for c in seq)
            liga.append(f"sub {names} by {cmap[ord(dest)]};")
        features = "".join("feature "+tag+" { "+" ".join(rows)+" } "+tag+";"
                           for tag, rows in [("kern", rules), ("liga", liga), ("salt",alternates)] if rows)
        visual,components=visual_features(project,cmap)
        features=visual+features
        extra=project.get("features","").strip()
        if len(extra)>65536 or re.search(r"\binclude\s*\(",extra,re.I):
            raise ValueError("External files and oversized rules are not supported")
        if project.get("auto_layout"):
            from fontTools.unicodedata import script,ot_tags_from_script
            scripts={tag for c in project["glyphs"] for tag in ot_tags_from_script(script(c))}
            if not re.search(r"\blanguagesystem\s",extra):
                languages="languagesystem DFLT dflt; "+"".join(
                    f"languagesystem {tag} dflt; " for tag in sorted(scripts-{"DFLT"}))
                extra=languages+extra
            features+=automatic_layout(project,cmap,widths,components)
        if features or extra:
            from fontTools.feaLib.parser import Parser
            from io import StringIO
            tree=Parser(StringIO(extra+"\n"+features),glyphNames=order,followIncludes=False).parse()
            addOpenTypeFeatures(fb.font,tree)
        if project.get("hints","").strip():
            if cff:
                raise ValueError("Manual grid fitting requires TrueType")
            from fontTools.ttLib.tables.ttProgram import Program
            instructions={}
            for spec in project["hints"].split():
                c,points=spec.split("=")
                name=cmap[ord(c)]
                code=instructions.setdefault(name,[])
                for point in points.split(","):
                    if not re.fullmatch("[xy][0-9]{1,5}",point):
                        raise ValueError("A=x0,y1")
                    idx=int(point[1:])
                    if idx>=len(glyphs[name].coordinates) or idx>32767 or len(code)>500:
                        raise ValueError("Invalid point index or too many instructions")
                    code.extend(["SVTCA[1]" if point[0]=="x" else "SVTCA[0]","PUSHW[ ]",str(idx),"MDAP[1]"])
            for name,code in instructions.items():
                program=Program()
                program.fromAssembly(code)
                glyphs[name].program=program
            fb.font["maxp"].maxStackElements=1
            fb.font["maxp"].maxSizeOfInstructions=max(len(glyphs[n].program.getBytecode()) for n in instructions)
    return fb.font


def build(source, family, out, formats):
    if not re.fullmatch(r"[a-zA-Z][a-zA-Z0-9 ]{0,42}", family):
        raise ValueError("Choose an ASCII family name (letters, spaces, digits)")
    art = {}
    for file in sorted(source.glob("*.svg")):
        if not re.fullmatch(r"U\+[0-9A-Fa-f]{4,6}", file.stem):
            raise ValueError(f"Name each file by Unicode, e.g. U+0041.svg: {file}")
        cp = int(file.stem[2:], 16)
        if cp <= 32 or cp > 0x10FFFF or 0xD800 <= cp <= 0xDFFF or cp in art:
            raise ValueError(f"Duplicate or invalid code point: {file}")
        art[cp] = read_art(file)
    if not art:
        raise ValueError("No SVG files")
    outputs = {}
    for ext in formats:
        path = out / (family.replace(" ", "") + "-Regular." + ext)
        if path.exists():
            raise FileExistsError(path)
        font = compile_face(family, art, ext == "otf")
        font.flavor = ext if ext.startswith("woff") else None
        buf = BytesIO()
        font.save(buf)
        with TTFont(BytesIO(buf.getvalue())) as check:
            if set(check.getBestCmap()) != set(art) | {32}:
                raise ValueError("Unicode round trip failed")
        outputs[path] = buf.getvalue()
    out.mkdir(parents=True, exist_ok=True)
    for path, data in outputs.items():
        with path.open("xb") as dest:
            dest.write(data)
        print(path)


def outline(path, advance, upm=1000):
    from fontTools.pens.boundsPen import BoundsPen
    pen = BoundsPen(None)
    parse_path(path, pen)
    if not pen.bounds:
        return None
    x, y, r, b = pen.bounds
    if r <= x or b <= y:
        return None
    k = 1000 / upm
    return dict(path=path, bounds=[x, y, r-x, b-y], height=max(1, round((b-y)*k)),
                baseline=round(-b*k), left=round(x*k), right=round((advance-r)*k))


def pen_path(draw, upm, advance, glyphset=None):
    from fontTools.pens.svgPathPen import SVGPathPen
    target = SVGPathPen(glyphset)
    draw(TransformPen(target, (1, 0, 0, -1, 0, 0)))
    return outline(target.getCommands(), advance, upm)


def project_bytes(project):
    import json
    data = json.dumps(project, ensure_ascii=False).encode()
    if len(data) > 8 * 1024**2:
        raise ValueError("Project exceeds 8 MiB")
    return b"CDP1" + data


def bakery(data):
    import json
    import sys
    import subprocess
    import tempfile
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        (folder / "Studio.ttf").write_bytes(data)
        result = subprocess.run(
            [sys.executable, "-I", "-X", "utf8", "-c", "from fontbakery.cli import main; main()",
             "check-universal", "--skip-network", "--json", "report.json", "Studio.ttf"],
            cwd=tmp, timeout=120, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE)
        report = folder / "report.json"
        if not report.exists():
            raise RuntimeError(result.stderr.decode(errors="replace")[-300:])
        raw = report.read_bytes()
        if not json.loads(raw).get("result"):
            raise ValueError("No FontBakery checks")
        return raw


def trace_photo(raw, chars):
    import tempfile
    import vtracer
    from PIL import Image, ImageOps
    from fontTools.pens.svgPathPen import SVGPathPen
    c, = chars
    image = Image.open(BytesIO(raw), formats=["PNG","JPEG"])
    if image.width * image.height > 16000000:
        raise ValueError("16 MP")
    image = ImageOps.exif_transpose(image)
    image.thumbnail((1600,1600))
    bg = Image.new("RGBA",image.size,"white")
    bg.alpha_composite(image.convert("RGBA"))
    gray = ImageOps.autocontrast(bg.convert("L"))
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp)/"art.png"
        dst = Path(tmp)/"art.svg"
        gray.save(src)
        vtracer.convert_image_to_svg_py(str(src),str(dst),colormode="binary",
                                        mode="spline",filter_speckle=4,path_precision=3)
        if dst.stat().st_size > 2000000:
            raise ValueError("Too many contours")
        pen=SVGPathPen(None)
        for el in ET.parse(dst).getroot():
            if not el.tag.endswith("path"):
                continue
            match=re.fullmatch(r"translate\(([-.0-9]+)[, ]+([-.0-9]+)\)",el.get("transform","translate(0 0)"))
            if not match:
                raise ValueError("Unsupported transform")
            dx,dy=map(float,match.groups())
            parse_path(el.attrib["d"],TransformPen(pen,(1,0,0,1,dx,dy)))
    g=outline(pen.getCommands(),gray.width,gray.height)
    if not g:
        raise ValueError("Missing ink")
    g.update(height=700,left=50,right=50,baseline=0)
    return project_bytes(dict(family="Photo",author="",license="",kern="",liga="",glyphs={c:g}))


def compose_marks(art, text):
    import unicodedata as ud
    from fontTools.pens.svgPathPen import SVGPathPen
    # Canonical decompositions only. Use real combining marks from the project.
    candidates = text or (chr(i) for i in range(0x110000) if ud.decomposition(chr(i)))
    for c in candidates:
        parts=ud.normalize("NFD",c)
        if len(parts)<2 or c in art or any(k not in art for k in parts):
            continue
        base=art[parts[0]]
        advance=base["left"]+base["right"]+base["bounds"][2]*base["height"]/base["bounds"][3]
        path=transformed(base)
        top=-base["height"]-base["baseline"]
        bottom=-base["baseline"]
        for ch in parts[1:]:
            mark=art[ch]
            x,y,w,h=mark["bounds"]
            scale=mark["height"]/h
            below=ud.combining(ch) in (202,220)
            if ud.combining(ch) not in (202,220,230):
                break
            target=SVGPathPen(None)
            pos=bottom+30 if below else top-30-mark["height"]
            parse_path(mark["path"],TransformPen(target,(scale,0,0,scale,advance/2-(x+w/2)*scale,pos-y*scale)))
            path+=target.getCommands()
            if below:
                bottom=pos+mark["height"]
            else:
                top=pos
        else:
            g=outline(path,advance)
            if g and g["height"]<=4000 and abs(g["baseline"])<=2000:
                art[c]=g


def layered(font, project, svg):
    from fontTools.colorLib.builder import buildCOLR, buildCPAL
    from fontTools.ttLib import newTable
    from fontTools.pens.svgPathPen import SVGPathPen
    cmap=font.getBestCmap()
    layers={}
    docs=[]
    palette=[]
    for line in project.get("layers","").split():
        base,values=line.split("=")
        name=cmap[ord(base)]
        gid=font.getGlyphID(name)
        if name in layers:
            raise ValueError("Duplicate base glyph")
        layers[name]=[]
        paths=[]
        for item in values.split(","):
            letter,color=item.split(":")
            if not re.fullmatch("[a-fA-F0-9]{6}",color):
                raise ValueError("RRGGBB")
            rgb=tuple(i/255 for i in bytes.fromhex(color))+(1.,)
            if rgb not in palette:
                palette.append(rgb)
            layer=cmap[ord(letter)]
            layers[name].append((layer,palette.index(rgb)))
            pen=SVGPathPen(None)
            parse_path(transformed(project["glyphs"][letter]),pen)
            paths.append(f'<path d="{pen.getCommands()}" fill="#{color}"/>')
        docs.append(('<svg xmlns="http://www.w3.org/2000/svg"><g id="glyph%d">%s</g></svg>' %
                     (gid,"".join(paths)),gid,gid))
    if not layers:
        raise ValueError("A=A:0066ff,B:ff5500")
    if svg:
        table=newTable("SVG ")
        table.docList=sorted(docs,key=lambda v:v[1])
        font["SVG "]=table
    else:
        font["COLR"]=buildCOLR(layers,version=0)
        font["CPAL"]=buildCPAL([palette])


def add_metadata(font, p):
    limits={"OS/2.usWeightClass":(1,1000),"OS/2.usWidthClass":(1,9),
            "OS/2.sTypoAscender":(0,32767),"OS/2.sTypoDescender":(-32768,0),
            "OS/2.sTypoLineGap":(0,32767),"hhea.ascent":(0,32767),
            "hhea.descent":(-32768,0),"hhea.lineGap":(0,32767),
            "post.italicAngle":(-90,90),"post.underlinePosition":(-32768,32767),
            "post.underlineThickness":(0,32767)}
    for rule in p.get("tables","").split():
        key,value=rule.split("=")
        if key not in limits or not limits[key][0]<=int(value)<=limits[key][1]:
            raise ValueError("Invalid table field or range: "+key)
        tag,field=key.split(".")
        setattr(font[tag],field,int(value))
    for field,index in (("copyright",0),("vendor",8),("description",10),("url",11),("license_url",14)):
        value=p.get(field,"").strip()
        if value:
            font["name"].setName(value,index,3,1,1033)


def source_art(raw, settings):
    family = "Studio Copy"
    art = {}
    wanted = set(settings.get("chars", ""))
    def add(cp, make):
        if not (32 < cp <= 0x10ffff) or 0xd800 <= cp <= 0xdfff:
            return
        c = chr(cp)
        if c.isspace() or (not c.isprintable() and unicodedata.category(c) != "Co") or (wanted and c not in wanted):
            return
        if len(art) >= 8192:
            raise ValueError("Select fewer characters (8192 max)")
        g = make()
        if g:
            art[c] = g

    fmt = settings.get("source")
    if fmt=="expert":
        return edit_binary(raw,settings)
    if fmt=="ttx":
        with TTFont(BytesIO(raw),fontNumber=settings.get("index",0)) as face:
            buf=BytesIO()
            face.saveXML(buf)
            return buf.getvalue()
    if fmt=="photo":
        return trace_photo(raw,settings.get("chars",""))
    if fmt == "sfd":
        # Only literal spline records. Never execute SFD scripts or open external references.
        text = raw.decode("utf-8").replace("\r\n","\n")
        if not text.startswith("SplineFontDB:"):
            raise ValueError("Invalid SFD")
        upm = sum(int(re.search("^"+key+r": (\d+)", text, re.M)[1]) for key in ("Ascent","Descent"))
        def spline(block):
            from fontTools.pens.svgPathPen import SVGPathPen
            pen = SVGPathPen(None)
            active = False
            for line in block.splitlines():
                fields = line.split()
                if len(fields)<4:
                    continue
                for op, n in (("m",2),("l",2),("c",6)):
                    if len(fields)>n and fields[n]==op:
                        pts=[(float(fields[i]),-float(fields[i+1])) for i in range(0,n,2)]
                        if op=="m":
                            if active:
                                pen.closePath()
                            active=True
                            pen.moveTo(*pts)
                        elif op=="l":
                            pen.lineTo(*pts)
                        else:
                            pen.curveTo(*pts)
            if active:
                pen.closePath()
            return pen.getCommands()
        records={}
        for block in text.split("StartChar:")[1:]:
            enc=re.search(r"Encoding: -?\d+ (-?\d+) (\d+)",block)
            width=re.search(r"^Width: (\d+)",block,re.M)
            if enc and width:
                records[int(enc[2])]=(int(enc[1]),int(width[1]),block)
        def draw(index,stack,budget):
            from fontTools.pens.svgPathPen import SVGPathPen
            if index in stack or len(stack)>24 or index not in records:
                raise ValueError("Invalid SFD component")
            block=records[index][2]
            target=SVGPathPen(None)
            current=None
            for line in block.splitlines():
                if line in ("Fore","Back") or line.startswith("Layer: "):
                    current=line
                if current in ("Fore",None):
                    if line=="SplineSet":
                        current="reading"
                        lines=[]
                    elif line.startswith("Refer: "):
                        fields=line.split()
                        a,b,c,d,dx,dy=map(float,fields[4:10])
                        budget[0]-=1
                        if budget[0]<0:
                            raise ValueError("Too many SFD components")
                        path=draw(int(fields[1]),stack|{index},budget)
                        parse_path(path,TransformPen(target,(a,-b,-c,d,dx,-dy)))
                elif current=="reading":
                    if line=="EndSplineSet":
                        parse_path(spline("\n".join(lines)),target)
                        current="Fore"
                    else:
                        lines.append(line)
            return target.getCommands()
        for idx,(cp,width,_) in records.items():
            add(cp,lambda:outline(draw(idx,set(),[256]),width,upm))
    elif fmt in ("ufoz","glyphs"):
        if fmt == "glyphs":
            import glyphsLib
            from io import StringIO
            masters=glyphsLib.to_ufos(glyphsLib.load(StringIO(raw.decode("utf-8"))))
            index=settings.get("master_index",0)
            if not 0<=index<len(masters):
                raise ValueError(f"Master 1..{len(masters)}")
            ufo=masters[index]
        else:
            import zipfile
            from ufoLib2 import Font
            with zipfile.ZipFile(BytesIO(raw)) as z:
                if any(".." in x.filename.split("/") or x.filename.startswith("/") or "\\" in x.filename or ":" in x.filename for x in z.infolist()):
                    raise ValueError("Unsafe archive path")
                if len(z.infolist())>20000 or sum(x.file_size for x in z.infolist()) > 32*1024**2:
                    raise ValueError("UFOZ exceeds 32 MiB")
            import tempfile
            with tempfile.TemporaryDirectory() as folder:
                file = Path(folder)/"source.ufoz"
                file.write_bytes(raw)
                ufo = Font.open(file, lazy=False)
        for g in ufo:
            for cp in g.unicodes:
                add(cp, lambda:pen_path(g.draw,ufo.info.unitsPerEm,g.width,ufo))
    elif fmt == "png":
        from PIL import Image
        c, = wanted
        image = Image.open(BytesIO(raw),formats=["PNG"])
        if max(image.size)>2048:
            raise ValueError("2048 px")
        image.thumbnail((256,256))
        bg=Image.new("RGBA",image.size,"white")
        bg.alpha_composite(image.convert("RGBA"))
        ink=bg.convert("L")
        runs=[]
        for y in range(ink.height):
            start=None
            for x in range(ink.width+1):
                if x<ink.width and ink.getpixel((x,y))<128:
                    if start is None:
                        start=x
                elif start is not None:
                    runs.append(f"M{start} {y}V{y+1}H{x}V{y}Z")
                    start=None
        g=outline("".join(runs),ink.width,ink.height)
        if g and c.isprintable() and not c.isspace():
            g.update(height=700,left=50,right=50,baseline=0)
            art[c]=g
    else:
        with TTFont(BytesIO(raw),fontNumber=settings.get("index",0)) as face:
            gs=face.getGlyphSet(location=settings.get("axes") or None)
            for cp,name in sorted(face.getBestCmap().items()):
                add(cp,lambda:pen_path(gs[name].draw,face["head"].unitsPerEm,gs[name].width,gs))
    if not art:
        raise ValueError("No matching outlines")
    return project_bytes(dict(family=family,glyphs=art,kern="",liga="",author="",license=""))


def transformed(g, sx=1, skew=0):
    from fontTools.pens.svgPathPen import SVGPathPen
    x,y,w,h=g["bounds"]
    k=g["height"]/h
    pen=SVGPathPen(None)
    parse_path(g["path"], TransformPen(pen,(k*sx,0,-k*skew,k,
        g["left"]-k*x*sx+skew*(g["baseline"]+k*(y+h)),-g["baseline"]-k*(y+h))))
    return pen.getCommands()


def update_project(p, action, text):
    import unicodedata
    art=p["glyphs"]
    if action=="marks":
        compose_marks(art,text)
    elif action=="accents":
        for c in text or "ÁÀÂÃÄÉÊÈÍÓÔÕÖÚÜÇÑáàâãäéêèíóôõöúüçñ":
            parts=unicodedata.normalize("NFD",c)
            if len(parts)!=2 or c in art or parts[0] not in art:
                continue
            base,mark=parts
            accents={"́":"M-85 0L15 -120H115L-25 0Z","̀":"M85 0L-15 -120H-115L25 0Z",
                "̂":"M-140 0L-35 -115H35L140 0H55L0 -58L-55 0Z",
                "̃":"M-150 -20Q-120 -150 0 -90Q80 -45 100 -110H150Q120 20 0 -40Q-80 -85 -100 -20Z",
                "̈":"M-130 0V-90H-40V0ZM40 0V-90H130V0Z",
                "̧":"M-20 -5H50L20 40Q130 100 0 165L-80 150V100Q65 130 -50 65Z"}
            if mark not in accents:
                continue
            from fontTools.pens.svgPathPen import SVGPathPen
            target=SVGPathPen(None)
            g=art[base]
            w=g["bounds"][2]*g["height"]/g["bounds"][3]
            parse_path(accents[mark],TransformPen(target,(1,0,0,1,g["left"]+w/2,
                -g["baseline"]-(0 if mark=="̧" else g["height"]+45))))
            art[c]=outline(transformed(g)+target.getCommands(),w+g["left"]+g["right"])
    elif action=="spacing":
        for c,g in art.items():
            if text and c not in text:
                continue
            w=g["bounds"][2]*g["height"]/g["bounds"][3]
            g["left"]=g["right"]=round(max(20,min(85,0.12*w)))
    elif action in ("kern","pairs"):
        from fontTools.pens.boundsPen import BoundsPen
        from fontTools.pens.recordingPen import RecordingPen
        from fontTools.pens.pointInsidePen import PointInsidePen
        pairs=text.split() or ["AV","VA","WA","AW","TA","AT","To","Te","Yo","LT","FA","PA","LY","YA"]
        if action=="pairs":
            chars=sorted(set(text or art).intersection(art))
            if not 1<=len(chars)<=128:
                raise ValueError("Select 1–128 characters")
            pairs=(a+b for a in chars for b in chars)
        rules=dict(item.split("=") for item in p["kern"].split())
        profiles={}
        def profile(c):
            if c not in profiles:
                g=art[c]
                pen=RecordingPen()
                parse_path(transformed(g),pen)
                b=BoundsPen(None)
                pen.replay(b)
                x,y,r,d=b.bounds
                rows={}
                for row in range(round(y),round(d)+1,25):
                    row=25*round(row/25)
                    inside=[]
                    for i in range(32):
                        col=x+(r-x)*(i+0.5)/32
                        test=PointInsidePen(None,(col,row))
                        pen.replay(test)
                        if test.getResult():
                            inside.append(col)
                    if inside:
                        rows[row]=(min(inside),r+g["right"]-max(inside))
                profiles[c]=rows
            return profiles[c]
        for pair in pairs:
            if len(pair)!=2 or not set(pair)<=art.keys():
                continue
            a,b=map(profile,pair)
            gaps=[a[y][1]+b[y][0] for y in a.keys()&b.keys()]
            if gaps:
                rules.setdefault(pair,str(max(-250,min(100,round(90-min(gaps))))))
        p["kern"]=" ".join(f"{k}={v}" for k,v in rules.items())
    elif action in ("italic","condensed","bold","light","repair"):
        for c,g in art.items():
            if text and c not in text:
                continue
            sx=0.78 if action=="condensed" else 1
            path=transformed(g,sx,0.21 if action=="italic" else 0)
            if action in ("bold","light","repair"):
                import pathops
                from fontTools.pens.svgPathPen import SVGPathPen
                original=pathops.Path()
                parse_path(path,original.getPen())
                if action!="repair":
                    stroke=pathops.Path(original)
                    stroke.stroke(36,pathops.LineCap.ROUND_CAP,pathops.LineJoin.ROUND_JOIN,4)
                    stroke.convertConicsToQuads(0.25)
                    original=pathops.op(original,stroke,pathops.PathOp.UNION if action=="bold" else pathops.PathOp.DIFFERENCE)
                original.simplify()
                target=SVGPathPen(None)
                original.draw(target)
                path=target.getCommands()
            w=g["bounds"][2]*g["height"]/g["bounds"][3]*sx
            result=outline(path,w+g["left"]+g["right"])
            if not result:
                raise ValueError("Empty outline "+c)
            art[c]=result
    else:
        raise ValueError("Unknown operation")
    return project_bytes(p)

def variable_font(first, second, mix, width=None, custom=None):
    from fontTools.designspaceLib import DesignSpaceDocument
    from fontTools.varLib import build as build_var
    from fontTools.varLib.instancer import instantiateVariableFont
    if set(first.getBestCmap()) != set(second.getBestCmap()):
        raise ValueError("Masters need the same character set")
    doc=DesignSpaceDocument()
    doc.addAxisDescriptor(name="Weight",tag="wght",minimum=400,default=400,maximum=900)
    if width is not None:
        import copy
        doc.addAxisDescriptor(name="Width",tag="wdth",minimum=75,default=100,maximum=100)
    for pos,font in [(400,first),(900,second)]:
        for name in font.getGlyphOrder():
            a=first["glyf"][name]
            b=second["glyf"][name]
            if a.numberOfContours!=b.numberOfContours or (a.numberOfContours and
                (a.endPtsOfContours!=b.endPtsOfContours or list(a.flags)!=list(b.flags))):
                raise ValueError("Incompatible master "+name)
        location={"Weight":pos}
        if width is not None:
            location["Width"]=100
            narrow=copy.deepcopy(font)
            for glyph in narrow.getGlyphOrder():
                obj=narrow["glyf"][glyph]
                if obj.numberOfContours:
                    obj.coordinates.scale((0.75,1))
                    obj.coordinates.toInt()
                    obj.recalcBounds(narrow["glyf"])
                advance,left=narrow["hmtx"][glyph]
                narrow["hmtx"][glyph]=(round(advance*0.75),round(left*0.75))
            if custom:
                narrow=custom[pos]
                if narrow.getBestCmap()!=first.getBestCmap():
                    raise ValueError("Width master character mismatch")
                for key in first.getGlyphOrder():
                    a=first["glyf"][key]
                    b=narrow["glyf"][key]
                    if a.numberOfContours!=b.numberOfContours or (a.numberOfContours and
                        (a.endPtsOfContours!=b.endPtsOfContours or list(a.flags)!=list(b.flags))):
                        raise ValueError("Width topology mismatch "+key)
            doc.addSourceDescriptor(name="Narrow"+str(pos),font=narrow,location={"Weight":pos,"Width":75})
        doc.addSourceDescriptor(name=str(pos),font=font,location=location)
    vf=build_var(doc)[0]
    if not mix:
        return vf
    location={"wght":mix}
    if width is not None:
        location["wdth"]=width
    return instantiateVariableFont(vf,location)


def color_font(font, colors):
    from fontTools.colorLib.builder import buildCOLR, buildCPAL
    palette=[]
    layers={}
    for c,code in colors.items():
        if not re.fullmatch("[0-9a-fA-F]{6}",code):
            raise ValueError("RRGGBB")
        name=font.getBestCmap()[ord(c)]
        layers[name]=[(name,len(palette))]
        palette.append(tuple(bytes.fromhex(code)[i]/255 for i in range(3))+(1.,))
    if not palette:
        raise ValueError("Assign colors first")
    font["COLR"]=buildCOLR(layers,version=0)
    font["CPAL"]=buildCPAL([palette])


def fixed_glyph(source, name, replacement):
    """Remove outline deltas while retaining advance deltas on phantom points."""
    glyf=source["glyf"]
    replacement.recalcBounds(glyf)
    if not replacement.numberOfContours:
        raise ValueError("Empty replacement")
    if "gvar" in source:
        for variation in source["gvar"].variations.get(name, []):
            if len(variation.coordinates)<4:
                raise ValueError("Invalid phantom points")
            left,right,top,bottom=(pt or (0,0) for pt in variation.coordinates[-4:])
            variation.coordinates=[None]*len(replacement.coordinates)+[
                (0,0),(right[0]-left[0],0),(0,0),(0,bottom[1]-top[1])]
    glyf[name]=replacement
    return replacement.xMin


def check_references(source, names):
    # Point attachment and composite instructions depend on the old point order.
    glyf=source["glyf"]
    from collections import defaultdict
    parents=defaultdict(list)
    for name in source.getGlyphOrder():
        if name not in names and glyf[name].isComposite():
            for component in glyf[name].components:
                parents[component.glyphName].append(name)
    pending=list(names)
    seen=set(names)
    while pending:
        for name in parents[pending.pop()]:
            if name in seen:
                continue
            glyph=glyf[name]
            program=getattr(glyph,"program",None)
            if (program and program.getBytecode()) or any(hasattr(c,"firstPt") for c in glyph.components):
                raise ValueError("Also replace dependent composite "+name)
            seen.add(name)
            pending.append(name)


def master_regions(source, masters):
    axes={a.axisTag:a for a in source["fvar"].axes}
    if len(masters) not in (1,3) or not all(masters):
        raise ValueError("Pin the heavy master and both optional width masters")
    if "wght" not in axes or axes["wght"].defaultValue>=axes["wght"].maxValue:
        raise ValueError("Requires a positive wght range")
    regions=[{"wght":(0,1,1)}]
    if len(masters)==3:
        if "wdth" not in axes or axes["wdth"].minValue>=axes["wdth"].defaultValue:
            raise ValueError("Requires a negative wdth range")
        regions.append({"wdth":(-1,-1,0)})
        regions.append({**regions[0],**regions[1]})
    if "CFF2" not in source:
        if "gvar" not in source:
            raise ValueError("Requires gvar or CFF2")
        return regions,None
    from fontTools.varLib import builder
    top=source["CFF2"].cff.topDictIndex[0]
    if not hasattr(top,"VarStore"):
        raise ValueError("Missing CFF2 variation store")
    store=top.VarStore.otVarStore
    start=len(store.VarRegionList.Region)
    store.VarRegionList.Region.extend(builder.buildVarRegion(r,list(axes)) for r in regions)
    store.VarRegionList.RegionCount+=len(regions)
    idx=len(store.VarData)
    store.VarData.append(builder.buildVarData(list(range(start,start+len(regions))),[],optimize=False))
    store.VarDataCount+=1
    return regions,idx


def differences(values):
    base,heavy,*narrow=values
    result=[heavy-base]
    if narrow:
        result.extend([narrow[0]-base,narrow[1]-narrow[0]-heavy+base])
    if any(abs(x)>32767 for x in result):
        raise ValueError("Master delta too large")
    return result


def interpolate_outline(source,name,drawings,transform,regions,idx):
    if idx is None:
        from fontTools.ttLib.tables.TupleVariation import TupleVariation
        base=source["glyf"][name]
        outlines=[base]
        for drawing in drawings:
            target=TTGlyphPen(None)
            pen=Cu2QuPen(target,max_err=0.5,reverse_direction=True)
            parse_path(transformed(drawing),TransformPen(pen,transform))
            other=target.glyph()
            if (other.numberOfContours!=base.numberOfContours or
                other.endPtsOfContours!=base.endPtsOfContours or list(other.flags)!=list(base.flags)):
                raise ValueError("Incompatible TrueType master "+name)
            outlines.append(other)
        tuples=[TupleVariation(region,[]) for region in regions]
        for pts in zip(*(g.coordinates for g in outlines),strict=True):
            x,y=zip(*pts)
            for variation,dx,dy in zip(tuples,differences(x),differences(y),strict=True):
                variation.coordinates.append((dx,dy))
        for variation in tuples:
            variation.coordinates.extend([(0,0)]*4)
            source["gvar"].variations.setdefault(name,[]).append(variation)
        return
    top=source["CFF2"].cff.topDictIndex[0]
    char=top.CharStrings[name]
    programs=[char.program]
    for drawing in drawings:
        target=T2CharStringPen(None,None,CFF2=True)
        parse_path(transformed(drawing),TransformPen(Qu2CuPen(target,max_err=0.5,all_cubic=True),transform))
        programs.append(target.getCharString(optimize=False).program)
    output=[idx,"vsindex"]
    for row in zip(*programs,strict=True):
        if any(isinstance(token,str) for token in row):
            if len(set(row))!=1:
                raise ValueError("Incompatible CFF2 master "+name)
            output.append(row[0])
        else:
            output.append(row[0])
            deltas=differences(row)
            if any(deltas):
                output.extend([*deltas,1,"blend"])
    char.program=output


def studio(job):
    import shutil
    import subprocess
    import tempfile
    p, fmt = job["project"], job["format"]
    if job.get("action"):
        return update_project(p, job["action"], job.get("chars",""))
    family = p["family"].strip()
    if not re.fullmatch(r"[a-zA-Z][a-zA-Z0-9 ]{0,42}", family):
        raise ValueError("Family: ASCII A-Z, 0-9, spaces, max 43")
    art = {}
    for char, g in p["glyphs"].items():
        if ord(char) <= 32 or not 1 <= g["height"] <= 4000:
            raise ValueError("Invalid character or height")
        art[ord(char)] = (*g["bounds"], [g["path"]])
    if fmt=="points":
        p={**p,"features":"","substitutions":[],"auto_layout":False,"hints":"","kern":"","liga":"","alternates":"","classes":"","tables":""}
    if not art or len(art)>8192:
        raise ValueError("1..8192 glyphs required")
    font = compile_face(family, art, fmt == "otf", p)
    add_metadata(font,p)
    if fmt=="points":
        import json
        c,=job["chars"]
        obj=font["glyf"][font.getBestCmap()[ord(c)]]
        if len(obj.coordinates)>8192:
            raise ValueError("8192 points")
        return b"CDPT"+json.dumps(list(obj.coordinates)).encode()
    if fmt=="patch":
        source=TTFont(BytesIO(job["original"]),fontNumber=job["index"])
        keep=bool(job.get("keep_axes")) and "fvar" in source
        if not keep and "fvar" in source:
            from fontTools.varLib.instancer import instantiateVariableFont
            values=job.get("axes",{})
            limits={a.axisTag:values.get(a.axisTag,a.defaultValue) for a in source["fvar"].axes}
            instantiateVariableFont(source,limits,inplace=True,static=True)
        if not ("glyf" in source or "CFF " in source or "CFF2" in source) or any(k in source for k in ("COLR","SVG ","CBDT","sbix","VARC")):
            raise ValueError("Requires monochrome TTF / CFF")
        cmap=source.getBestCmap()
        scale=source["head"].unitsPerEm/1000
        if not job["chars"] and not p.get("tables","").strip():
            raise ValueError("Select characters to replace")
        selected=sorted(set(job["chars"]))
        masters=job.get("patch_masters")
        if masters:
            if not keep or not selected:
                raise ValueError("Select characters in a variable font")
            regions,idx=master_regions(source,masters)
        if keep and selected:
            names={cmap[ord(c)] for c in selected}
            if len(names)!=len(selected):
                raise ValueError("Multiple characters target the same glyph")
            if "glyf" in source:
                check_references(source,names)
        for c in selected:
            name=cmap[ord(c)]
            g=p["glyphs"][c]
            advance=g["left"]+g["right"]+g["bounds"][2]*g["height"]/g["bounds"][3]
            transform=(scale,0,0,-scale,0,0)
            if "CFF " in source or "CFF2" in source:
                cff2="CFF2" in source
                top=source["CFF2" if cff2 else "CFF "].cff.topDictIndex[0]
                old=top.CharStrings[name]
                private=old.private
                delta=None if cff2 else round(advance*scale)-private.nominalWidthX
                target=T2CharStringPen(delta,None,CFF2=cff2)
                pen=Qu2CuPen(target,max_err=0.5,all_cubic=True)
                parse_path(transformed(g),TransformPen(pen,transform))
                top.CharStrings[name]=target.getCharString(private=private,globalSubrs=top.GlobalSubrs,optimize=not masters)
            else:
                target=TTGlyphPen(None)
                pen=Cu2QuPen(target,max_err=0.5,reverse_direction=True)
                parse_path(transformed(g),TransformPen(pen,transform))
                if keep:
                    bearing=fixed_glyph(source,name,target.glyph())
                else:
                    source["glyf"][name]=target.glyph()
            if keep:
                if "glyf" not in source:
                    from fontTools.pens.boundsPen import BoundsPen
                    bounds=BoundsPen(None)
                    top.CharStrings[name].draw(bounds)
                    if not bounds.bounds:
                        raise ValueError("Empty replacement")
                    bearing=round(bounds.bounds[0])
                source["hmtx"][name]=(source["hmtx"][name][0],bearing)
            else:
                source["hmtx"][name]=(round(advance*scale),round(g["left"]*scale))
            if masters:
                interpolate_outline(source,name,[m["glyphs"][c] for m in masters],transform,regions,idx)
        add_metadata(source,p)
        for tag in ("DSIG","hdmx","LTSH","VDMX"):
            if tag in source:
                del source[tag]
        source.flavor=None
        output=BytesIO()
        source.save(output)
        with TTFont(BytesIO(output.getvalue())) as check:
            if check.getBestCmap()!=cmap:
                raise ValueError("Changed Unicode mapping")
        return output.getvalue()
    expected=set(font.getBestCmap())
    if fmt in ("variable","instance"):
        other=job["master"]
        second={ord(c):(*g["bounds"],[g["path"]]) for c,g in other["glyphs"].items()}
        custom={}
        if job.get("width") is not None and job.get("narrow"):
            for weight,master in zip((400,900),job["narrow"],strict=True):
                if not master:
                    raise ValueError("Pin both width masters")
                shapes={ord(c):(*g["bounds"],[g["path"]]) for c,g in master["glyphs"].items()}
                custom[weight]=compile_face(family,shapes,False,master)
        font=variable_font(font,compile_face(family,second,False,other),
                           job["weight"] if fmt=="instance" else None,job.get("width"),custom)
    if fmt in ("layers","svg"):
        layered(font,p,fmt=="svg")
    if fmt=="color":
        color_font(font,p.get("colors",{}))
    font.flavor = fmt if fmt in ("woff", "woff2") else None
    buf = BytesIO()
    font.save(buf)
    with TTFont(BytesIO(buf.getvalue())) as check:
        if set(check.getBestCmap()) != expected:
            raise ValueError("Unicode round trip failed")
    if fmt=="audit":
        return bakery(buf.getvalue())
    if fmt=="install":
        raise ValueError("Installation requires a separate confirmed desktop action")
    if fmt not in ("sfd","hint"):
        return buf.getvalue()
    # FontForge sees only our own generated TrueType file, never a supplied script.
    exe = shutil.which("fontforge")
    if not exe or not Path(exe).is_absolute():
        raise RuntimeError("FontForge not found in PATH")
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "face.ttf").write_bytes(buf.getvalue())
        command = ('Open("face.ttf"); SelectAll(); AutoHint(); AutoInstr(); Generate("hint.ttf")'
                   if fmt=="hint" else 'Open("face.ttf"); Save("face.sfd")')
        subprocess.run([exe, "-lang=ff", "-c", command],
                       cwd=tmp, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                       stderr=subprocess.DEVNULL, timeout=45, check=True)
        if fmt=="hint":
            output=(Path(tmp)/"hint.ttf").read_bytes()
            with TTFont(BytesIO(output)) as hinted:
                if set(hinted.getBestCmap())!=expected:
                    raise ValueError("Hinting changed Unicode")
            return output
        file = Path(tmp) / "face.sfd"
        if file.stat().st_size > 64 * 1024**2:
            raise ValueError("64 MiB")
        data = file.read_bytes()
        if not data.startswith(b"SplineFontDB:"):
            raise ValueError("Invalid SFD")
        return data


if __name__ == "__main__":
    import sys
    if len(sys.argv) == 1 and sys.argv[0] == "-c":
        import json
        settings=json.loads(sys.stdin.buffer.readline(2*1024**2))
        if settings.get("source")=="expert" and settings.get("write"):
            size=int.from_bytes(sys.stdin.buffer.read(4),"big")
            if not 0<=size<=1048576:
                raise ValueError("Invalid edit size")
            settings["content"]=sys.stdin.buffer.read(size).decode("utf8")
        if settings.get("patch"):
            import struct
            size=struct.unpack(">I",sys.stdin.buffer.read(4))[0]
            job=json.loads(sys.stdin.buffer.read(size))
            job["original"]=sys.stdin.buffer.read()
            sys.stdout.buffer.write(studio(job))
            sys.exit(0)
        result=(source_art(sys.stdin.buffer.read(),settings) if settings.get("source")
                else studio(json.load(sys.stdin.buffer)))
        sys.stdout.buffer.write(result)
        sys.exit(0)
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("source", type=Path)
    cli.add_argument("family")
    cli.add_argument("out", type=Path)
    cli.add_argument("--formats", nargs="+", choices=["ttf", "otf", "woff", "woff2"],
                     default=["ttf", "otf", "woff"])
    opts = cli.parse_args()
    build(opts.source, opts.family, opts.out, opts.formats)
