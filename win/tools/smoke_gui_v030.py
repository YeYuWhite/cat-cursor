"""App-level testing using owned windows, message dispatch and QA virtual pointer. No global click/motion injection."""
from pathlib import Path
import tempfile,subprocess as sp,os,time,sys,ctypes as C,ctypes.wintypes as W,json
from smoke_gui import U,V,fn,send,shot,wait_window,click
def status(layer):
    v=send(layer,0x8000+61,0,0);return ((v>>32)-1,v&0xffffffff)
def config(p):return dict(x.split('=',1) for x in p.read_text().splitlines() if '=' in x)
def main():
    fn(U,'SetProcessDpiAwarenessContext',W.BOOL,V)(V(-4));exe=Path(sys.argv[1]).resolve();out=Path(sys.argv[2]);out.mkdir(exist_ok=True,parents=True)
    visible=fn(U,'IsWindowVisible',W.BOOL,V);rect=fn(U,'GetWindowRect',W.BOOL,V,C.POINTER(W.RECT))
    with tempfile.TemporaryDirectory() as td:
        cfg=Path(td)/'CatCursorRust';cfg.mkdir();ini=cfg/'settings.ini';ini.write_text('enabled=true\ncoat=0\nsize=0.9\ncompanion=true\nsound=false\nscroll=false\nshake=false\nnap=false\nvolume_reaction=false\n')
        p=sp.Popen([str(exe),'--qa-instance','--qa-panel-hover'],env={**os.environ,'LOCALAPPDATA':td})
        layer=None
        try:
            layer=wait_window(p.pid,'CatCursorRust.Layer','Cat Cursor')
            # Same callback path invoked by an actual tray click; message only to our own test window.
            send(layer,0x8000+21,1,0x202);panel=wait_window(p.pid,'CatCursorRust.Settings')
            time.sleep(.45)
            assert visible(V(layer)), 'BUG: desktop cat must not vanish with pointer inside settings'
            shot(panel,out/'01-existing-off.png')
            click(panel,268,542,360,814)
            c=config(ini);assert all(c[k]=='true' for k in ['sound','scroll','shake','nap','volume_reaction']),c
            for i in [5,6,7]:
                click(panel,31+(i%4)*77+35,89+(i//4)*57+20,360,814)
                assert config(ini)['coat']==str(i)
            click(panel,267,223,360,814);assert config(ini)['soft']=='false'
            click(panel,150,223,360,814);assert config(ini)['soft']=='true'
            click(panel,31+77+35,89+57+20,360,814);assert config(ini)['coat']=='5'
            shot(panel,out/'02-enabled-calico.png')
            # Real App.command -> Brain -> timer -> successful UpdateLayeredWindow. Cursor is a QA coordinate only.
            click(panel,285,627,360,814);time.sleep(.45);a=status(layer);time.sleep(.45);b=status(layer)
            assert a[0]==12 and b[0]==12 and b[1]>a[1] and visible(V(layer)),(a,b)
            cr,pr=W.RECT(),W.RECT();rect(layer,C.byref(cr));rect(panel,C.byref(pr))
            assert cr.right<pr.left or cr.left>pr.right,(cr,pr)
            shot(panel,out/'03-spin-preview.png')
            click(panel,300,32,360,814);time.sleep(.15);assert config(ini)['enabled']=='false' and not visible(V(layer))
            click(panel,179,628,360,814);time.sleep(.35);a=status(layer);time.sleep(.35);b=status(layer)
            assert a[0]==13 and b[0]==13 and b[1]>a[1] and visible(V(layer)),(a,b)
            time.sleep(2.4);assert not visible(V(layer)) and config(ini)['enabled']=='false'
            click(panel,300,32,360,814);assert config(ini)['enabled']=='true'
            click(panel,128,791,360,814);ins=wait_window(p.pid,'CatCursorRust.Inspector');time.sleep(.2)
            shot(ins,out/'04-mechanism.png');click(ins,620,640);shot(ins,out/'05-bones.png')
            click(ins,594,33);shot(ins,out/'06-sprites.png');click(ins,80,170);shot(ins,out/'07-frames.png')
            click(ins,510,33);shot(ins,out/'08-playground.png')
            send(ins,0x10,0,0);send(layer,0x10,0,0);assert p.wait(timeout=6)==0
            print('PASS: real tray callback to visible setup, migrated off config unchanged until explicit restore, 3 new breeds and style, actual preview submissions while hover and paused, return to pause, all 3 inspector pages, no real cursor movement.')
        finally:
            if p.poll() is None:
                if layer:send(layer,0x10,0,0)
                try:p.wait(2)
                except sp.TimeoutExpired:p.terminate();p.wait()
if __name__=='__main__':main()
