# python3 pack.py OUT.pcm A.wav.pt B.wav.pt: boards joined softly, 24 kHz, 16 bit
import torch,numpy as np,sys
o=None
for f in sys.argv[2:]:
    x=torch.load(f).numpy()[1200:-1200].astype(float);X=np.fft.rfft(x);fr=np.fft.rfftfreq(len(x),1/24000);X*=np.clip((fr-60)/40,0,1);x=np.fft.irfft(X,len(x));x/=x.std()
    if o is None:o=x
    else:
        n=2400;t=np.linspace(0,np.pi/2,n);o=np.concatenate([o[:-n],o[-n:]*np.cos(t)+x[:n]*np.sin(t),x[n:]])
y=np.clip(o*3276.8,-32767,32767);print(sys.argv[1],len(o)/24000,'s clipped',(abs(o)>9.99).sum(),'peak %.1f'%abs(o).max());y.astype('<i2').tofile(sys.argv[1])
