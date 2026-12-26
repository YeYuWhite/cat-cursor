"""Native Windows smoke test. Targets only windows owned by our subprocess; no synthetic system input, screen or desktop capture. Pillow is only for QA output."""
import ctypes as C, ctypes.wintypes as W, subprocess, sys, tempfile, time, os, hashlib
from pathlib import Path
from PIL import Image
U=C.WinDLL('user32'); G=C.WinDLL('gdi32'); V=C.c_void_p
def fn(d,n,r,*a):
    f=getattr(d,n);f.argtypes=a;f.restype=r;return f
send=fn(U,'SendMessageW',C.c_ssize_t,V,W.UINT,C.c_size_t,C.c_ssize_t)
getrect=fn(U,'GetClientRect',W.BOOL,V,C.POINTER(W.RECT))
getclass=fn(U,'GetClassNameW',C.c_int,V,W.LPWSTR,C.c_int)
gettitle=fn(U,'GetWindowTextW',C.c_int,V,W.LPWSTR,C.c_int)
getpid=fn(U,'GetWindowThreadProcessId',W.DWORD,V,C.POINTER(W.DWORD))
getdc=fn(U,'GetDC',V,V); freedc=fn(U,'ReleaseDC',C.c_int,V,V)
cd=fn(G,'CreateCompatibleDC',V,V); sel=fn(G,'SelectObject',V,V,V)
dd=fn(G,'DeleteDC',W.BOOL,V); dobj=fn(G,'DeleteObject',W.BOOL,V)
dib=fn(G,'CreateDIBSection',V,V,V,W.UINT,C.POINTER(V),V,W.DWORD)
def wins(pid):
    found={}
    @C.WINFUNCTYPE(W.BOOL,V,C.c_ssize_t)
    def visit(h,_):
        p=W.DWORD(); getpid(h,C.byref(p))
        if p.value==pid:
            c=C.create_unicode_buffer(128);t=C.create_unicode_buffer(128);getclass(h,c,128);gettitle(h,t,128);found[(c.value,t.value)]=h
        return True
    U.EnumWindows(visit,0);return found
def shot(h,path):
    r=W.RECT();getrect(h,C.byref(r));w=r.right;ht=r.bottom;dc=getdc(h);mem=cd(dc)
    import struct
    hdr=C.create_string_buffer(struct.pack('<IiiHHIIIIII',40,w,-ht,1,32,0,0,0,0,0,0)+bytes(4))
    bits=V();bmp=dib(dc,hdr,0,C.byref(bits),None,0);old=sel(mem,bmp)
    try:
        # WM_PRINTCLIENT asks our inspector renderer for its own pixels, never the desktop.
        assert fn(U,'PrintWindow',W.BOOL,V,V,W.UINT)(h,mem,1); G.GdiFlush();data=C.string_at(bits,w*ht*4);im=Image.frombytes('RGB',(w,ht),data,'raw','BGRX')
        im.save(path); assert len(im.getcolors(w*ht))>10, (w,ht,len(im.getcolors(w*ht)))
        im.save(path); return hashlib.sha256(im.tobytes()).hexdigest()
    finally:sel(mem,old);dobj(bmp);dd(mem);freedc(h,dc)
def click(h,x,y):
    r=W.RECT();getrect(h,C.byref(r));l=(int(y*r.bottom/450)<<16)|int(x*r.right/620)
    send(h,0x201,1,l);send(h,0x202,0,l)
def main():
    # Match the app's per-monitor V2 context; screen captures otherwise clip at 150% scaling.
    fn(U,'SetProcessDpiAwarenessContext',W.BOOL,V)(V(-4))
    exe=Path(sys.argv[1]).resolve();out=Path(sys.argv[2]);out.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory() as td:
        cfg=Path(td)/'CatCursorRust';cfg.mkdir();(cfg/'settings.ini').write_text('sound=false\nhotkey=false\n')
        p=subprocess.Popen([str(exe),'--inspector'],env={**os.environ,'LOCALAPPDATA':td})
        layer=None
        try:
            for _ in range(60):
                found=wins(p.pid);layer=found.get(('CatCursorRust.Layer','Cat Cursor')); ins=next((v for (k,_),v in found.items() if k=='CatCursorRust.Inspector'),None)
                if layer and ins:break
                time.sleep(.05)
            assert layer and ins and p.poll() is None,found
            assert send(layer,0x84,0,0)==-1
            q=subprocess.run([str(exe)],env={**os.environ,'LOCALAPPDATA':td},timeout=5);assert q.returncode==0
            time.sleep(.15);images=[]
            images.append(shot(ins,out/'01-rig.png'))
            click(ins,250,25);images.append(shot(ins,out/'02-clips.png'))
            click(ins,130,100);images.append(shot(ins,out/'03-frames.png'))
            click(ins,80,100);images.append(shot(ins,out/'04-scrub.png'))
            click(ins,460,25);images.append(shot(ins,out/'05-playground.png'))
            assert len(set(images))==5
            click(ins,580,105);send(ins,0x20a,120<<16,0)
            send(ins,0x10,0,0);assert not U.IsWindowVisible(V(ins))
            send(layer,0x10,0,0);assert p.wait(timeout=5)==0
            print('PASS: native tray app entry + singleton, transparent hit-test, rig/gallery/frame/scrub/playground visually distinct, close/exit; no test process remains.')
        finally:
            if p.poll() is None:
                if layer:send(layer,0x10,0,0)
                try:p.wait(2)
                except subprocess.TimeoutExpired:p.terminate();p.wait()
if __name__=='__main__':main()
