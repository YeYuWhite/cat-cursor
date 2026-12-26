"""Frame pacing while moving our own non-activating native popup, never the user's windows."""
from pathlib import Path
import ctypes as C,ctypes.wintypes as W,subprocess as sp,time,json,sys
from smoke_gui import U,V,fn,wins
from compare_perf import safe_state,gpu
from bench import host_cpu,load_pct
def run(exe,out,label):
    before=safe_state();start=host_cpu()
    p=sp.Popen([str(exe.resolve()),'--bench-live','active','--seconds','8','--report',str(out.resolve())])
    popup=None
    try:
        # Own ordinary native panel. No real pointer motion or window activation.
        create=fn(U,'CreateWindowExW',V,W.DWORD,W.LPCWSTR,W.LPCWSTR,W.DWORD,C.c_int,C.c_int,C.c_int,C.c_int,V,V,V,V)
        move=fn(U,'SetWindowPos',W.BOOL,V,V,C.c_int,C.c_int,C.c_int,C.c_int,W.UINT)
        destroy=fn(U,'DestroyWindow',W.BOOL,V)
        popup=create(0x08000000|0x80,'STATIC','Cat Cursor QA - controlled window motion',0x80000000|0x10000000,330,300,330,220,None,None,None,None)
        assert popup
        end=time.perf_counter()+6.;n=0;t=time.perf_counter()
        while time.perf_counter()<end:
            # Small sweeping moves, equivalent to compositor work from dragging a lightweight window.
            assert move(popup,None,330+(n%90)*3,300+int(35*((n%30)/30)),0,0,0x10|0x4|0x1)
            n+=1;t+=1/60;time.sleep(max(0,t-time.perf_counter()))
        assert p.wait(timeout=8)==0
        data=json.loads(out.read_text());data.update(version=label,moves=n,system_before=before,system_after=gpu(),system_cpu_pct=load_pct(start,host_cpu()))
        assert data['frames']==data['present_ok']
        return data
    finally:
        if popup:destroy(popup)
        if p.poll() is None:p.terminate();p.wait()
def main():
    old,new,out=map(Path,sys.argv[1:]);out.mkdir(exist_ok=True,parents=True)
    data=[run(old,out/'old.json','v0.1.0'),run(new,out/'new.json','v0.2.0')]
    (out/'results.json').write_text(json.dumps(data,indent=2));print(json.dumps(data))
if __name__=='__main__':main()
