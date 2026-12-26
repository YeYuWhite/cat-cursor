"""Sequential Windows render-path comparisons; no physical input manipulation."""
from pathlib import Path
import subprocess as sp,json,time,sys
from bench import host_cpu,load_pct
from compare_perf import safe_state,gpu
def main():
    old,new,out=map(Path,sys.argv[1:4]);out.mkdir(exist_ok=True,parents=True)
    jobs=[(old,'v0.2.0','active',165,0,'classic'),(new,'v0.3.0','active',165,0,'classic'),(new,'v0.3.0','active',165,0,'soft'),(new,'v0.3.0','active',165,5,'soft'),(new,'v0.3.0','active',165,6,'soft'),(new,'v0.3.0','active',165,7,'soft'),(new,'v0.3.0','active',300,5,'soft'),(old,'v0.2.0','sleep',165,0,'classic'),(new,'v0.3.0','sleep',165,5,'soft'),(new,'v0.3.0','pause',165,5,'soft')]
    jobs.extend((new,'v0.3.0',m,165,5,'soft') for m in ['purr-path','spin-path','tease-path','volume-path'])
    rows=[]
    for i,(exe,version,mode,hz,coat,style) in enumerate(jobs):
        before=safe_state();start=host_cpu();report=(out/f'{i}-{version}-{mode}-{hz}-{coat}-{style}.json').resolve()
        args=[str(exe.resolve()),'--bench-live',mode,'--seconds',str(7 if mode=='active' else 5),'--fps',str(hz),'--coat',str(coat),'--report',str(report)]
        if version=='v0.3.0':args+=['--style',style]
        sp.run(args,timeout=16,check=True)
        row=json.loads(report.read_text());row.update(version=version,requested_hz=hz,coat=coat,style=style,system_cpu_pct=load_pct(start,host_cpu()),system_before=before,system_after=gpu())
        print(json.dumps(row),flush=True);rows.append(row);(out/'all.json').write_text(json.dumps(rows,indent=2))
        if mode!='pause':assert row['opaque_pixel_click_through'] and row['frames']>0 and row['present_ok']==row['frames']
        if mode.endswith('-path'):
            j=['purr-path','spin-path','tease-path','volume-path'].index(mode)
            assert row['qa_actions'][j]>0,(mode,row['qa_actions'])
        if row['system_after'].get('temp_C',0)>=83:raise RuntimeError('GPU temperature rose; stopping')
        time.sleep(.65)
if __name__=='__main__':main()
