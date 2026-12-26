"""Run sequentially on Windows. The synthetic input drives the real application/Win32 presentation path, not the physical pointer. No third-party dependencies."""
import argparse,ctypes,json,subprocess,time
from pathlib import Path
def host_cpu():
    vals=[ctypes.c_ulonglong() for _ in range(3)]
    if not ctypes.windll.kernel32.GetSystemTimes(*map(ctypes.byref,vals)):return None
    return tuple(x.value for x in vals)
def load_pct(a,b):
    if not (a and b):return None
    i,k,u=[y-x for x,y in zip(a,b)]
    return round(100*(k+u-i)/max(1,k+u),1)
def main():
    p=argparse.ArgumentParser();p.add_argument('exe',type=Path);p.add_argument('out',type=Path);p.add_argument('--seconds',type=int,default=20);a=p.parse_args()
    a.out.mkdir(exist_ok=True,parents=True); rows=[]
    for i,mode in enumerate(('pause','active','idle','active','idle')):
        report=a.out/f'{i}-{mode}.json'; t0=host_cpu()
        subprocess.run([str(a.exe.resolve()),'--bench-live',mode,'--seconds',str(a.seconds),'--report',str(report.resolve())],timeout=a.seconds+15,check=True)
        row=json.loads(report.read_text());row['host_total_cpu_pct']=load_pct(t0,host_cpu());rows.append(row);print(row,flush=True)
        assert row.get('input_ready',row['raw_mouse_registered']) and row['transparent_style']
        if mode!='pause':assert row['opaque_pixel_click_through'] and row['present_ok']==row['frames'] and row['frames']>0
    (a.out/'all.json').write_text(json.dumps(rows,indent=2))
if __name__=='__main__':main()
