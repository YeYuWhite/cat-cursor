"""Sequential same-host benchmark. No pointer movement or real input synthesis."""
from pathlib import Path
import subprocess as sp,json,time,sys,ctypes
from bench import host_cpu,load_pct
def gpu():
    try:
        g=sp.check_output(['nvidia-smi','--query-gpu=temperature.gpu,utilization.gpu','--format=csv,noheader,nounits'],timeout=3,text=True).strip().splitlines()[0]
        temp,util=[int(v.strip()) for v in g.split(',')];return {'temp_C':temp,'util_pct':util}
    except (OSError,ValueError,sp.SubprocessError,IndexError):return {}
def safe_state():
    a=host_cpu();time.sleep(.35);cp=load_pct(a,host_cpu());gp=gpu()
    if cp and cp>75 or gp.get('temp_C',0)>=83 or gp.get('util_pct',0)>85:raise RuntimeError('High background load; stop and retry later: '+str((cp,gp)))
    return {'cpu_pct':cp,**gp}
def main():
    old,new,out=map(Path,sys.argv[1:4]);out.mkdir(exist_ok=True,parents=True)
    jobs=[(old,'v0.1.0','active',0),(new,'v0.2.0','active',0),(old,'v0.1.0','idle',0),(new,'v0.2.0','idle',0),(new,'v0.2.0','active',60),(new,'v0.2.0','active',300),(old,'v0.1.0','sleep',0),(new,'v0.2.0','sleep',0),(new,'v0.2.0','pause',0)]
    rows=[]
    jobs.append((new,'v0.2.0','active',165))
    for i,(exe,version,mode,hz) in enumerate(jobs):
        before=safe_state();start=host_cpu();report=(out/f'{i}-{version}-{mode}-{hz}.json').resolve()
        args=[str(exe.resolve()),'--bench-live',mode,'--seconds','9' if mode not in ('pause','sleep') else '6','--report',str(report)]
        if hz:args+=['--fps',str(hz)]
        coat=4 if i==len(jobs)-1 else 0
        if coat:args+=['--coat',str(coat)]
        sp.run(args,timeout=19,check=True)
        row=json.loads(report.read_text());row.update(version=version,requested_hz=hz,coat=coat,system_cpu_pct=load_pct(start,host_cpu()),system_before=before,system_after=gpu())
        print(json.dumps(row),flush=True);rows.append(row)
        (out/'all.json').write_text(json.dumps(rows,indent=2))
        if mode!='pause':assert row['opaque_pixel_click_through'] and row['frames']>0 and row['present_ok']==row['frames']
        if row['system_after'].get('temp_C',0)>=83:raise RuntimeError('GPU temperature rose; stopping')
        time.sleep(1)
if __name__=='__main__':main()
