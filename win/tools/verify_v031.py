"""Short sequential native Windows regression. Synthetic logical paths only, no user input."""
import sys,json,time,subprocess as sp
from pathlib import Path
from compare_perf import safe_state,gpu
from bench import host_cpu,load_pct
def main():
 old,new,out=map(Path,sys.argv[1:]);out.mkdir(exist_ok=True,parents=True)
 rows=[]
 jobs=[(old,'v0.3.0','active',0,165,5),(new,'v0.3.1','active',0,165,5),(old,'v0.3.0','active',5,165,5),(new,'v0.3.1','active',5,165,5),(new,'v0.3.1','active',5,300,5),(old,'v0.3.0','sleep',0,165,4),(new,'v0.3.1','sleep',0,165,4)]
 cases=['companion-west','companion-east','companion-north','companion-south','companion-top-left','companion-top-right','companion-bottom-left','companion-bottom-right','companion-revisit']
 jobs.extend((new,'v0.3.1',c,0,165,5 if c=='companion-revisit' else 4) for c in cases)
 for i,(exe,vers,mode,coat,hz,duration) in enumerate(jobs):
  before=safe_state();start=host_cpu();p=(out/f'{i}-{vers}-{mode}-{coat}-{hz}.json').resolve()
  sp.run([str(exe.resolve()),'--bench-live',mode,'--seconds',str(duration),'--fps',str(hz),'--coat',str(coat),'--report',str(p)],timeout=duration+12,check=True)
  d=json.loads(p.read_text());d.update(version=vers,coat=coat,requested_hz=hz,system_before=before,system_after=gpu(),system_cpu_pct=load_pct(start,host_cpu()))
  assert d['present_ok']==d['frames'] and d['frames']>0 and d['opaque_pixel_click_through'],d
  if mode in cases:
   assert d['ending_action']==3 and d['dock_error']<4,(mode,d['dock_error'],d['ending_action'])
   allowed={
    'companion-west':['left','upper-left','lower-left'],
    'companion-east':['right','upper-right','lower-right'],
    'companion-north':['above','upper-left','upper-right'],
    'companion-south':['below','lower-left','lower-right'],
    'companion-top-left':['right','lower-right','below'],
    'companion-top-right':['left','lower-left','below'],
    'companion-bottom-left':['above','upper-right','right'],
    'companion-bottom-right':['above','upper-left','left']
   }
   if mode in allowed:assert d['dock_slot'] in allowed[mode],(mode,d['dock_slot'])
  rows.append(d);print(json.dumps(d),flush=True);(out/'all.json').write_text(json.dumps(rows,indent=2))
  if d['system_after'].get('temp_C',0)>=83:raise RuntimeError('GPU temperature threshold reached; stopping')
  time.sleep(.5)
if __name__=='__main__':main()
