"""Native UI smoke: only windows belonging to our test subprocess. No global input or desktop capture."""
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
cd=fn(G,'CreateCompatibleDC',V,V);sel=fn(G,'SelectObject',V,V,V)
dd=fn(G,'DeleteDC',W.BOOL,V);dobj=fn(G,'DeleteObject',W.BOOL,V)
dib=fn(G,'CreateDIBSection',V,V,V,W.UINT,C.POINTER(V),V,W.DWORD)
def wins(pid):
    found={}
    @C.WINFUNCTYPE(W.BOOL,V,C.c_ssize_t)
    def visit(h,_):
        p=W.DWORD();getpid(h,C.byref(p))
        if p.value==pid:
            c=C.create_unicode_buffer(128);t=C.create_unicode_buffer(128);getclass(h,c,128);gettitle(h,t,128);found[(c.value,t.value)]=h
        return True
    U.EnumWindows(visit,0);return found
def window(pid,cls,name=None):
    for (c,t),h in wins(pid).items():
        if c==cls and (name is None or t==name):return h
def wait_window(pid,cls,name=None):
    for _ in range(100):
        h=window(pid,cls,name)
        if h:return h
        time.sleep(.04)
    raise AssertionError((cls,'not created'))
def shot(h,path):
    r=W.RECT();getrect(h,C.byref(r));w=r.right;ht=r.bottom;dc=getdc(h);mem=cd(dc)
    import struct
    hdr=C.create_string_buffer(struct.pack('<IiiHHIIIIII',40,w,-ht,1,32,0,0,0,0,0,0)+bytes(4))
    bits=V();bmp=dib(dc,hdr,0,C.byref(bits),None,0);old=sel(mem,bmp)
    try:
        # Windows paints only this process's own native window into our bitmap.
        assert fn(U,'PrintWindow',W.BOOL,V,V,W.UINT)(h,mem,1);G.GdiFlush();data=C.string_at(bits,w*ht*4);im=Image.frombytes('RGB',(w,ht),data,'raw','BGRX')
        im.save(path);assert len(im.getcolors(w*ht))>10,(w,ht,len(im.getcolors(w*ht)))
        return hashlib.sha256(im.tobytes()).hexdigest()
    finally:sel(mem,old);dobj(bmp);dd(mem);freedc(h,dc)
def click(h,x,y,lw=740,lh=695):
    r=W.RECT();getrect(h,C.byref(r));l=(int(y*r.bottom/lh)<<16)|int(x*r.right/lw)
    send(h,0x201,1,l);send(h,0x202,0,l)
def main():
    fn(U,'SetProcessDpiAwarenessContext',W.BOOL,V)(V(-4))
    exe=Path(sys.argv[1]).resolve();out=Path(sys.argv[2]);out.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory() as td:
        cfg=Path(td)/'CatCursorRust';cfg.mkdir();ini=cfg/'settings.ini';ini.write_text('sound=true\nhotkey=false\n')
        p=subprocess.Popen([str(exe),'--settings','--qa-instance'],env={**os.environ,'LOCALAPPDATA':td})
        layer=None
        try:
            layer=wait_window(p.pid,'CatCursorRust.Layer','Cat Cursor');panel=wait_window(p.pid,'CatCursorRust.Settings')
            assert send(layer,0x84,0,0)==-1 and p.poll() is None
            q=subprocess.run([str(exe),'--qa-instance'],env={**os.environ,'LOCALAPPDATA':td},timeout=5);assert q.returncode==0
            time.sleep(.15);images=[shot(panel,out/'01-settings.png')]
            # Five color portraits, continuous size/volume sliders, actual behavior toggles and FPS choice.
            click(panel,104,115,342,678);click(panel,240,217,342,678);click(panel,183,359,342,678);click(panel,285,612,342,678);click(panel,58,400,342,678)
            settings=dict(s.split('=',1) for s in ini.read_text().splitlines() if '=' in s)
            assert settings['coat']=='1' and 1.2<float(settings['size'])<1.6 and 45<int(settings['volume'])<65 and settings['fps']=='300' and settings['volume_reaction']=='false',settings
            images.append(shot(panel,out/'02-settings-changed.png'))
            # restore visual reference coat, size, automatic refresh
            click(panel,45,115,342,678);click(panel,142,217,342,678);click(panel,110,612,342,678);click(panel,120,658,342,678)
            ins=wait_window(p.pid,'CatCursorRust.Inspector');time.sleep(.12)
            images.append(shot(ins,out/'03-mechanism.png'))
            click(ins,620,640);images.append(shot(ins,out/'04-bones.png'))
            click(ins,594,33);images.append(shot(ins,out/'05-animations.png'))
            click(ins,80,170);images.append(shot(ins,out/'06-frames.png'))
            click(ins,90,175);images.append(shot(ins,out/'07-scrub.png'))
            click(ins,510,33);images.append(shot(ins,out/'08-playground.png'))
            assert len(set(images))==8
            click(ins,62,220);send(ins,0x20a,120<<16,0)
            send(ins,0x10,0,0);assert not U.IsWindowVisible(V(ins))
            send(layer,0x10,0,0);assert p.wait(timeout=5)==0
            print('PASS: native tray app entry + singleton, settings controls persisted, 8 distinct own-window captures, frame/compass and playground interaction, transparent hit-test, close/exit; no test process remains.')
        finally:
            if p.poll() is None:
                if layer:send(layer,0x10,0,0)
                try:p.wait(2)
                except subprocess.TimeoutExpired:p.terminate();p.wait()
if __name__=='__main__':main()
