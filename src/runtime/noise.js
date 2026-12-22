// Seeded gradient noise for effects using the SignalRGB noise API.
window.perlinNoise3d = class {
    noiseSeed(seed) { this.seed = seed | 0 }
    get(x, y=0, z=0) {
        const X=Math.floor(x), Y=Math.floor(y), Z=Math.floor(z);
        x-=X; y-=Y; z-=Z;
        const fade=t=>t*t*t*(t*(t*6-15)+10);
        const mix=(a,b,t)=>a+(b-a)*t;
        const grad=(i,j,k)=>{
            let h=Math.imul(X+i,73856093)^Math.imul(Y+j,19349663)^Math.imul(Z+k,83492791)^this.seed;
            h=Math.imul(h^(h>>>16),0x45d9f3b);
            h=(h^(h>>>16))&15;
            const u=h<8?x-i:y-j, v=h<4?y-j:(h===12||h===14?x-i:z-k);
            return (h&1?-u:u)+(h&2?-v:v);
        };
        const row=(j,k)=>mix(grad(0,j,k),grad(1,j,k),fade(x));
        const layer=k=>mix(row(0,k),row(1,k),fade(y));
        return Math.max(0,Math.min(1,0.5+0.5*mix(layer(0),layer(1),fade(z))));
    }
};
