"""Native owned-window paint costs, warm cache; PrintWindow timing is not display FPS."""
import os,subprocess as sp,sys,tempfile,time,struct,statistics,json
from pathlib import Path
import ctypes as C,ctypes.wintypes as W
from smoke_gui import U,G,V,fn,send,getrect,getdc,freedc,cd,sel,dd,dobj,dib,click,wait_window
from compare_perf import safe_state,gpu
from bench import host_cpu,load_pct
def measurements(h):
    r=W.RECT();getrect(h,C.byref(r));w=r.right;ht=r.bottom;dc=getdc(h);mem=cd(dc)
    hdr=C.create_string_buffer(struct.pack('<IiiHHIIIIII',40,w,-ht,1,32,0,0,0,0,0,0)+bytes(4))
    bits=V();bmp=dib(dc,hdr,0,C.byref(bits),None,0);prev=sel(mem,bmp)
    pr=fn(U,'PrintWindow',W.BOOL,V,V,W.UINT);flush=fn(G,'GdiFlush',W.BOOL)
    try:
        # Capture no screen or unrelated content; request rendering of own window only.
        for _ in range(3):assert pr(h,mem,1);flush()
        vals=[]
        for _ in range(24):
            t=time.perf_counter();assert pr(h,mem,1);flush();vals.append((time.perf_counter()-t)*1000);time.sleep(.035)
        vals.sort()
        return dict(width=w,height=ht,samples=len(vals),median_ms=statistics.median(vals),p95_ms=vals[22],max_ms=vals[-1])
    finally:sel(mem,prev);dobj(bmp);dd(mem);freedc(h,dc)
def main():
    fn(U,'SetProcessDpiAwarenessContext',W.BOOL,V)(V(-4));out=Path(sys.argv[3]);out.mkdir(exist_ok=True,parents=True)
    rows=[]
    for version,exe in [('v0.2.0',sys.argv[1]),('v0.3.0',sys.argv[2])]:
        before=safe_state()
        with tempfile.TemporaryDirectory() as td:
            cfg=Path(td)/'CatCursorRust';cfg.mkdir();(cfg/'settings.ini').write_text('sound=false\nenabled=false\ncoat=0\n')
            p=sp.Popen([str(Path(exe).resolve()),'--qa-instance','--inspector'],env={**os.environ,'LOCALAPPDATA':td})
            layer=None
            try:
                layer=wait_window(p.pid,'CatCursorRust.Layer','Cat Cursor');ins=wait_window(p.pid,'CatCursorRust.Inspector');time.sleep(.35)
                for page,xy in [('mechanism',(680,33)),('playground',(510,33)),('sprites',(594,33))]:
                    click(ins,*xy);time.sleep(.25);r=measurements(ins);r.update(version=version,page=page,system_before=before,system_after=gpu());rows.append(r);print(json.dumps(r),flush=True)
                    if r['system_after'].get('temp_C',0)>=83:raise RuntimeError('GPU temperature rose; stopping')
            finally:
                if layer:send(layer,0x10,0,0)
                try:p.wait(4)
                except sp.TimeoutExpired:p.terminate();p.wait()
        time.sleep(.5)
    (out/'gui.json').write_text(json.dumps(rows,indent=2))
if __name__=='__main__':main()
