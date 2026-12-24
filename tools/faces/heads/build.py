# Build app/ui/screens/heads/heads.js (faces F14): heads.src.js with the skin and eye shaders of the v7 head page
# (the kit's heads_v4.js) put in place, moved to three.js r149 (the app's copy).
# usage: python3 build.py KIT_DIR OUT_JS
import sys

kit, out = sys.argv[1:3]
here = __file__.rsplit('/', 1)[0]
src = open(f'{here}/heads.src.js').read()
v4 = open(f'{kit}/heads_v4.js').read()


def cut(a, b):
    i = v4.index(a); j = v4.index(b, i)
    return v4[i:j].rstrip() + '\n'


skin = cut('const NOISE=`', 'const mesh=new THREE.Mesh(geo,skinMat)')
eyes = cut('const eyeMat=', 'const eyes=')
# r149 splits sheen into a strength and a colour
old = 'sheen:new THREE.Color(0x251510)'
assert old in skin
skin = skin.replace(old, 'sheen:1,sheenColor:new THREE.Color(0x251510),sheenRoughness:.55')
# the approved renders' skin: Blender's specular level .35 (of .5) and no clear coat
skin = skin.replace('clearcoat:.06,clearcoatRoughness:.5,', 'specularIntensity:.55,')
old = 'clamp(brow*mix(.8,1.15,uGnm),0.,1.)'
assert old in skin
skin = skin.replace(old, 'clamp(brow*.8,0.,1.)')
# lips: v7's lip colour (the cheek times the group's measured lip-to-cheek ratio) instead of the v4 tint
old = 'sk=mix(sk,sk*mix(vec3(.95,.55,.55),vec3(.62,.42,.44),uDark)*(1.+.1*uLipT),lips*clamp(.75+.1*uLipT,.5,.9));'
assert old in skin
skin = skin.replace(old, 'sk=mix(sk,sk*uLipR*(1.+.1*uLipT),lips);')
old = 'uniform vec3 uSkin,uHair,uJersey;'
assert old in skin
skin = skin.replace(old, 'uniform vec3 uSkin,uHair,uJersey,uLipR;')
# brows: v7's Blender brows are hair-thin; the v4 page drew them 1.4 times wider for GNM heads
old = 'uBrowA.w*mix(1.,1.4,uGnm)'
assert old in skin
skin = skin.replace(old, 'uBrowA.w')
# the eye whites read too bright under the approved light (the v7 renders' sclera is a dimmer, warmer grey)
old = 'vec3 scl=vec3(.74,.68,.63)'
assert old in eyes
eyes = eyes.replace(old, 'vec3 scl=vec3(.62,.57,.53)')


def swap(a, b):
    global skin
    assert skin.count(a) == 1, (skin.count(a), a)
    skin = skin.replace(a, b)


# hair and beard edges: soft and uneven where nobody edged them up (heads.src.js hairMask, beardMask and edgeN, the same sums)
swap('float hairMask(vec3 p,float sd){', """uniform float uSoft;
float edgeN(vec3 p){return .10*(n3(p*9.)-.5)+.06*(n3(p*34.)-.5);}
float hairMask(vec3 p,float sd){""")
swap('float hl=mix(6.92,hy,smoothstep(.05,.95,p.z));', 'float hl=mix(6.92,hy,smoothstep(.05,.95,p.z))+uSoft*edgeN(p)*smoothstep(.2,.8,p.z);')
swap('float e=mix(.03,.006,uLineup);', 'float e=mix(.03,.006,uLineup)+.10*uSoft;')
swap('float up=6.86+(.20+.14*uCheek)*pow(smoothstep(.2,.7,ax),1.7);', 'float ck=smoothstep(.15,.4,ax);float up=6.86+(.20+.14*uCheek)*pow(smoothstep(.2,.7,ax),1.7)+.5*ck*edgeN(p+vec3(7.,0.,0.));')
swap('smoothstep(up-.05,up+.04,p.y)', 'smoothstep(up-.05-.10*ck,up+.04,p.y)')
# brows and the shade under a beard take the colour he was born with, not a dye
swap('col=mix(col,uHair*(0.8+.4*strands),', 'col=mix(col,mix(uNat,vec3(dot(uNat,vec3(.34))),.5)*(.5+.3*strands),')
swap('col=mix(col,uHair*mix(.7+.5*hn,.55+.35*hn,uBFull)', 'col=mix(col,uNat*mix(.7+.5*hn,.55+.35*hn,uBFull)')
swap('uniform vec3 uSkin,uHair,uJersey,uLipR;', 'uniform vec3 uSkin,uHair,uNat,uJersey,uLipR;')
# marks (heads.src.js SCAR, setInk): a scar is a thin line a little paler and smoother than the skin and breaks a brow it
# crosses; neck ink is a blue-black drawing under the skin's own colour
swap('   vec3 bumpN(', '''   uniform vec4 uScar[6];uniform int uScarN;uniform sampler2D uInk;uniform float uInkS;
   float scarAt(vec3 p){float m=0.;for(int i=0;i<6;i++){if(i>=uScarN)break;vec4 s=uScar[i];vec2 a=s.xy,d=s.zw-s.xy,q=p.xy-a+.010*(vec2(n3(p*40.),n3(p*40.+9.))-.5);float t=clamp(dot(q,d)/dot(d,d),0.,1.);
    float w=.011*(.55+.45*sin(t*3.14159));m=max(m,1.-smoothstep(w*.5,w*1.25,length(q-d*t)));}return m*smoothstep(.55,.8,p.z);}
   vec3 bumpN(''')
swap('float brow=(1.-smoothstep(bw*.6,bw,abs(p.y-browY)))', 'float scar=scarAt(p);float brow=(1.-.9*scar)*(1.-smoothstep(bw*.6,bw,abs(p.y-browY)))')
swap('   vec3 col=sk;\n', '''   sk=mix(sk,sk*mix(vec3(1.22,1.10,1.10),vec3(1.55,1.38,1.34),uDark),scar*.8);trBump+=scar*.9;
   if(uInkS!=0.){vec2 iq=vec2((p.z-.14)/.50,(p.y-5.86)/.50);if(p.x*uInkS>.2&&iq.x>0.&&iq.x<1.&&iq.y>0.&&iq.y<1.){float ik=texture2D(uInk,vec2(uInkS>0.?1.-iq.x:iq.x,iq.y)).r;sk=mix(sk,sk*vec3(.20,.24,.30)+vec3(.004,.006,.010),ik*.85);}}
   vec3 col=sk;
''')
assert '/*@SKIN@*/' in src and '/*@EYES@*/' in src
js = src.replace('/*@SKIN@*/', skin).replace('/*@EYES@*/', eyes)
head = ('// AFM drawn heads (faces F14). Built by tools/faces/heads/build.py from heads.src.js; edit those, not this file.\n'
        '// The face shapes are Google\'s GNM Head model (Apache 2.0) on MakeHuman\'s base mesh (CC0).\n')
open(out, 'w').write(head + js)
print(out, len(js) // 1024, 'KB')
