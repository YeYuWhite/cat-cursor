"""Windows native overlap/drag/edge delivery QA. Own transient popup only;
no movement/click injection, no focus stealing, no reads of other app titles/screens."""
import ctypes as C,ctypes.wintypes as W,subprocess as sp,time,sys,json
from pathlib import Path
from smoke_gui import wins,fn,U,V,send
getrect=fn(U,'GetWindowRect',W.BOOL,V,C.POINTER(W.RECT))
setpos=fn(U,'SetWindowPos',W.BOOL,V,V,C.c_int,C.c_int,C.c_int,C.c_int,W.UINT)
getwin=fn(U,'GetWindow',V,V,W.UINT)
fg=fn(U,'GetForegroundWindow',V)
post=fn(U,'PostMessageW',W.BOOL,V,W.UINT,C.c_size_t,C.c_ssize_t)
create=fn(U,'CreateWindowExW',V,W.DWORD,W.LPCWSTR,W.LPCWSTR,W.DWORD,C.c_int,C.c_int,C.c_int,C.c_int,V,V,V,V)
destroy=fn(U,'DestroyWindow',W.BOOL,V)
def above(a,b):
    # Walk neighboring windows only as opaque handles. No content/metadata is accessed.
    h=b
    for _ in range(500):
        h=getwin(h,3)
        if not h:return False
        if h==a:return True
    return False
def run(exe,out,new):
    report=(out/('new-menu.json' if new else 'old-menu.json')).resolve()
    p=sp.Popen([str(exe.resolve()),'--bench-live','events' if new else 'idle','--seconds','6','--report',str(report)])
    cup=None
    try:
        pet=None
        for _ in range(80):
            pet=wins(p.pid).get(('CatCursorRust.Layer','Cat Cursor'))
            if pet and U.IsWindowVisible(V(pet)):break
            time.sleep(.025)
        assert pet
        time.sleep(.3)
        r=W.RECT();getrect(pet,C.byref(r));x,y=r.left+10,r.top+10
        focus=fg()
        cup=create(0x08000000|0x80|8,'STATIC','Cat Cursor QA - own menu popup',0x80000000|0x10000000,x,y,180,120,None,None,None,None)
        assert cup
        assert setpos(cup,V(-1),x,y,180,120,0x10|0x40)
        time.sleep(.04)
        before=above(cup,pet)
        xy=(240<<16)|240
        if new:
            for k in (3,4,1,2,3,4,1,2,5,6):assert post(pet,0x8000+22,k,xy)
        time.sleep(.25)
        after=above(pet,cup)
        # Controlled window moves: repeatedly reposition our own native popup over the pet.
        for j in range(25):
            assert setpos(cup,V(-1),x+j,y+3*(j%3),180,120,0x10|0x40)
            time.sleep(.02)
        time.sleep(.25);after_drag=above(pet,cup)
        # NCHITTEST is the actual Win32 window procedure on the overlay.
        assert send(pet,0x84,0,0)==-1
        assert fg()==focus,'Another foreground window changed during test; abort this sample'
        destroy(cup);cup=None
        assert p.wait(timeout=9)==0
        data=json.loads(report.read_text())
        v={'before_popup_above_cat':before,'cat_above_popup_after':after,'cat_above_after_popup_moves':after_drag,'foreground_unchanged':True,'native_hit_test_transparent':True,'frames':data['frames'],'interval_p99_ms':data['interval_p99_ms'],'button_counts':data.get('button_counts'),'hook_ready':data.get('hook_ready')}
        if new:
            assert after and after_drag and data['button_counts'][:6]==[2,2,2,2,1,1],v
        return v
    finally:
        if cup:destroy(cup)
        if p.poll() is None:p.terminate();p.wait()
def main():
    fn(U,'SetProcessDpiAwarenessContext',W.BOOL,V)(V(-4))
    old,new,out=map(Path,sys.argv[1:]);out.mkdir(exist_ok=True,parents=True)
    data={'old':run(old,out,False),'new':run(new,out,True)}
    (out/'results.json').write_text(json.dumps(data,indent=2));print(json.dumps(data))
if __name__=='__main__':main()
