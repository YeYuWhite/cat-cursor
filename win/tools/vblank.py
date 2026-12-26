"""Query display timing via IDXGIOutput::WaitForVBlank only. No desktop capture."""
import ctypes as C, ctypes.wintypes as W, time,uuid,statistics,json
V=C.c_void_p
class DESC(C.Structure):
    _fields_=[('device',C.c_wchar*32),('rect',W.RECT),('attached',W.BOOL),('rotation',C.c_uint),('monitor',V)]
def method(p,index,restype,*args):
    v=C.cast(p,C.POINTER(C.POINTER(V)))[0]
    return C.WINFUNCTYPE(restype,V,*args)(v[index])
def release(p):method(p,2,C.c_ulong)(p)
def main():
    lib=C.WinDLL('dxgi')
    create=lib.CreateDXGIFactory1;create.argtypes=[V,C.POINTER(V)];create.restype=C.c_long
    iid=C.create_string_buffer(uuid.UUID('770aae78-f26f-4dba-a829-253c83d1b387').bytes_le);f=V()
    assert create(iid,C.byref(f))==0
    u=C.WinDLL('user32');mon=u.MonitorFromPoint;mon.argtypes=[W.POINT,W.DWORD];mon.restype=V
    target=mon(W.POINT(240,240),2)
    try:
        for i in range(16):
            a=V()
            if method(f,12,C.c_long,C.c_uint,C.POINTER(V))(f,i,C.byref(a))!=0:break
            try:
                for j in range(16):
                    o=V()
                    if method(a,7,C.c_long,C.c_uint,C.POINTER(V))(a,j,C.byref(o))!=0:break
                    try:
                        d=DESC()
                        if method(o,7,C.c_long,C.POINTER(DESC))(o,C.byref(d))!=0 or not d.attached or d.monitor!=target:continue
                        wait=method(o,10,C.c_long);times=[];start=last=time.perf_counter()
                        while time.perf_counter()-start<1.5:
                            if wait(o)!=0:break
                            now=time.perf_counter();times.append(now-last);last=now
                        elapsed=last-start
                        if times and elapsed>0.5:
                            times=sorted(times[1:]);print(json.dumps({'vblank_waits':len(times),'average_hz':len(times)/sum(times),'p50_ms':statistics.median(times)*1000,'p95_ms':times[int((len(times)-1)*.95)]*1000}));return
                    finally:release(o)
            finally:release(a)
    finally:release(f)
    raise RuntimeError('No attached output supporting WaitForVBlank')
if __name__=='__main__':main()
