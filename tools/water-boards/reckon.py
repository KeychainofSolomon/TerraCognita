# Reckons a board of running water out of plain noise (docs/research/sound.md).
# python3 reckon.py RECORDING.wav FROM TO SECONDS STEPS1 STEPS2 SEED OUT.wav
# The recording: 48 kHz, two channels, 16 bit. It is only measured.
import torch,numpy as np,wave,sys,time,math
torch.set_num_threads(2);torch.manual_seed(5)
SR=24000
def load(f,a,z):
    w=wave.open(f);x=np.frombuffer(w.readframes(-1),np.int16).reshape(-1,2)[int(a*48000):int(z*48000)].mean(1)/32768.
    X=np.fft.rfft(x);n=len(x)//2;X=X[:n//2+1];y=np.fft.irfft(X,n);return torch.tensor(y/y.std(),dtype=torch.float32)
RES=[(128,48),(512,128),(2048,512)]
W={n:torch.hann_window(n) for n,_ in RES}
def spec(x,n,h):
    X=torch.stft(x,n,h,window=W[n],return_complex=True,center=False,normalized=True)
    hi=int(9500/SR*n);lo=max(1,int(90/SR*n));X=X[lo:hi]
    return (X.real**2+X.imag**2+1e-7)**0.35
class Loss:
    def __init__(s,ref,more=True):
        s.more=more
        s.net={};s.norm={};s.tgt={}
        for n,h in RES:
            S=spec(ref,n,h);c=S.mean(1,keepdim=True);c=torch.maximum(c,0.02*c.max());L=S/c;m=L.mean(1,keepdim=True);d=L.std(1,keepdim=True);s.norm[n]=(c,m,d)
            F=S.shape[0];s.net[n]=[]
            for w in(1,5,17):
                # each filter looks at a neighbourhood of pitches, not at all at once
                K=72;k=torch.randn(K,F,w);cen=torch.rand(K,1)*F;wid=F*(0.02+0.2*torch.rand(K,1)**2)
                k=k*torch.exp(-0.5*((torch.arange(F)[None]-cen)/wid)**2)[...,None];k=k/k.flatten(1).norm(dim=1)[:,None,None];s.net[n].append((k,torch.randn(K)*0.5))
        s.tgt=s.stats(ref)
    def stats(s,x):
        out=[]
        for n,h in RES:
            c,m,d=s.norm[n];S=spec(x,n,h);L=(S/c-m)/d;T=L.shape[1]
            out+= [(L.mean(1),1.),((L**2).mean(1),1.),((L**3).mean(1),.3),((L.clamp(max=12)**4).mean(1),.03)]
            # how alike a pitch is to itself a while later, and to its neighbours
            for l in(1,2,4,8,16,32):
                if l<T//8: out.append(((L[:,l:]*L[:,:-l]).mean(1),.5))
            for l in(1,2,4,8,16):
                out.append(((L[l:]*L[:-l]).mean(1),.5))
            # what a pitch does after its neighbour did: how one gulp hangs together
            for l,k in((1,1),(1,3),(2,2),(3,6),(-1,1),(-1,3),(-2,2),(-3,6)):
                p,q=(L[l:],L[:-l]) if l>0 else (L[:l],L[-l:]);out.append(((p[:,k:]*q[:,:-k]).mean(1),.7))
            # and the same seen slowly, over tenths of a second
            if n==512 and s.more:
                for P in(4,16):
                    Q=torch.nn.functional.avg_pool1d(torch.nn.functional.avg_pool1d(L.T[None],4).transpose(1,2),P)[0]*P**.5
                    out+=[((Q@Q.T)/Q.shape[1],4.),((Q[:,1:]@Q[:,:-1].T)/(Q.shape[1]-1),4.)]
            for k,b in s.net[n]:
                f=torch.relu(torch.nn.functional.conv1d(L[None],k,b)[0]);G=f@f.T/f.shape[1];out.append((G,6.))
        return out
    def __call__(s,x):
        return sum(w*((a-b)**2).mean() for (a,w),(b,_) in zip(s.stats(x),s.tgt))*100
def run(ref,secs,iters,seed,log=print,more=False,start=None):
    torch.manual_seed(seed);n=int(secs*SR);loss=Loss(ref,more)
    X=torch.fft.rfft(ref);mag=torch.nn.functional.avg_pool1d((X.abs()**2)[None,None],201,1,100)[0,0].sqrt()
    N=torch.fft.rfft(torch.randn(n));mi=torch.nn.functional.interpolate(mag[None,None],N.shape[0],mode='linear')[0,0]
    x0=torch.fft.irfft(N*mi,n);x=(x0/x0.std() if start is None else start.clone()).requires_grad_()
    opt=torch.optim.LBFGS([x],lr=1.0,max_iter=iters,history_size=12,line_search_fn='strong_wolfe',tolerance_change=0,tolerance_grad=0);c=[0,time.time()]
    def f():
        opt.zero_grad();l=loss(x);l.backward();c[0]+=1
        if c[0]%25==1: log(c[0],'%.4f'%l.item(),'%.0fs'%(time.time()-c[1]),flush=True)
        return l
    opt.step(f);return x.detach(),x0/x0.std()
def save(f,x):
    x=x.numpy();x=x/np.abs(x).max()*.8;w=wave.open(f,'w');w.setnchannels(1);w.setsampwidth(2);w.setframerate(SR);w.writeframes((x*32767).astype(np.int16).tobytes());w.close()
if __name__=='__main__':
    # two stages: first the single events, then how they hang together
    f,a,z,secs,i1,i2,seed,o=sys.argv[1],*map(float,sys.argv[2:5]),*map(int,sys.argv[5:8]),sys.argv[8]
    ref=load(f,a,z);x,x0=run(ref,secs,i1,seed)
    if i2: x,_=run(ref,secs,i2,seed+100,more=True,start=x)
    save(o,x);torch.save(x,o+'.pt')
