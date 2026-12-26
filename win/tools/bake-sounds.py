"""Development only: convert the 14 upstream MIT cat Foley cues to a single PCM bank.
Requires PyAV. The Windows runtime never starts Python or FFmpeg."""
from pathlib import Path
import struct
import av
root = Path(__file__).resolve().parents[2]
names = "drop fall meow1 meow2 meow3 meow4 mew1 mew2 pat pats purr roll rub sleep".split()
bank = bytearray()
for name in names:
    pcm = bytearray()
    with av.open(str(root/'Sources/CatCursor/Resources/Sounds'/f'{name}.mp3')) as f:
        rs=av.AudioResampler(format='s16', layout='mono', rate=22050)
        def collect(frames):
            for frame in frames:
                pcm.extend(bytes(frame.planes[0])[:frame.samples*2])
        for frame in f.decode(audio=0):
            collect(rs.resample(frame))
        collect(rs.resample(None))
    assert len(pcm)>400
    bank.extend(struct.pack('<I', len(pcm)));bank.extend(pcm)
out = root/'win/assets/sounds.pcm'
out.parent.mkdir(exist_ok=True)
out.write_bytes(bank)
print(len(bank),len(names))
