const fs=require('fs'),z=require('zlib');
// Packs what a page needs: the program itself, and the painted skins.
//   node bake.js <the .wasm> <folder to put them in>
const [,,from,to]=process.argv,w=fs.readFileSync(from);
const crcT=[...Array(256)].map((_,n)=>{for(let k=0;k<8;k++)n=n&1?0xedb88320^(n>>>1):n>>>1;return n>>>0});
const crc=b=>{let c=~0;for(const x of b)c=crcT[(c^x)&255]^(c>>>8);return~c>>>0};
const chunk=(t,d)=>{const b=Buffer.concat([Buffer.from(t),d]),o=Buffer.alloc(8+b.length);o.writeUInt32BE(d.length);b.copy(o,4);o.writeUInt32BE(crc(b),4+b.length);return o};
const png=(d,s)=>{const r=Buffer.alloc(s*(s*3+1));for(let y=0;y<s;y++)Buffer.from(d.buffer,d.byteOffset+y*s*3,s*3).copy(r,y*(s*3+1)+1);const h=Buffer.alloc(13);h.writeUInt32BE(s,0);h.writeUInt32BE(s,4);h[8]=8;h[9]=2;return Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chunk('IHDR',h),chunk('IDAT',z.deflateSync(r,{level:9})),chunk('IEND',Buffer.alloc(0))])};
WebAssembly.instantiate(w).then(({instance:{exports:E}})=>{
 const o=to+'/';fs.mkdirSync(o,{recursive:true});fs.writeFileSync(o+'engine.json',JSON.stringify({wasm:w.toString('base64')}));
 const out=[];let t=Date.now();for(let k=0;k<E.kinds();k++){const p=E.paint(k,256);const d=new Uint8Array(E.memory.buffer,p,256*256*3).slice(),f=E.faces(k),m=Buffer.from(new Uint8Array(E.memory.buffer,E.marks(),f*12).slice());out.push({skin:png(d,256).toString('base64'),on:m.toString('base64')})}
 console.log('paint ms each',(Date.now()-t)/out.length);fs.writeFileSync(o+'skins.json',JSON.stringify(out));
});
