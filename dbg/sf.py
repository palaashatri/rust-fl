import glob
from fontTools.ttLib import TTFont
for p in sorted(glob.glob('/System/Library/Fonts/SFNS*.ttf')+glob.glob('/System/Library/Fonts/SFCompact*.ttf')): print('RES',p)
f=TTFont('/System/Library/Fonts/SFNS.ttf')
print('RES tables',' '.join(f.keys()), f['head'].unitsPerEm)
for a in f['fvar'].axes: print('RES axis',a.axisTag,a.minValue,a.defaultValue,a.maxValue)
for i in f['fvar'].instances: print('RES inst',f['name'].getDebugName(i.subfamilyNameID),i.coordinates)
if 'avar' in f: print('RES avar',{k:v for k,v in f['avar'].segments.items()})
t=f['trak'].horizData
for k,v in t.items(): print('RES trak',k,dict(v))
from fontTools.varLib.instancer import instantiateVariableFont
for sz in (11,13,20,30):
  for w in (400,700):
    g=instantiateVariableFont(TTFont('/System/Library/Fonts/SFNS.ttf'),{'opsz':max(f['fvar'].axes[1].minValue if f['fvar'].axes[1].axisTag=='opsz' else 17,min(28,sz)),'wght':w,**{a.axisTag:a.defaultValue for a in f['fvar'].axes if a.axisTag not in('opsz','wght')}})
    cm=g.getBestCmap(); print('RES adv',sz,w,{c:round(g['hmtx'][cm[ord(c)]][0]/f['head'].unitsPerEm*sz,3) for c in 'aeimnoHWT 0'})
