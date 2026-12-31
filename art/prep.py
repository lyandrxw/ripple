from PIL import Image, ImageFilter; import numpy as np
for src,name,d,b in [('ripple','ripple',11.8,2.4),('garden','garden',11.3,1.2),('dusk','dusk',20,1.0)]:
    a=np.asarray(Image.open(src+'-depth.png')).astype(float)/65535*40
    m=Image.fromarray(((a>d)*255).astype('uint8')).filter(ImageFilter.GaussianBlur(b))
    o=Image.new('LA',m.size,255); o.putalpha(m); o.save(name+'-mask.png',optimize=True)
    Image.open(src+'.png').convert('RGB').save(name+'.jpg',quality=93,subsampling=0)
