import bpy, sys, math, os, numpy as np
from mathutils import Vector
a=sys.argv[sys.argv.index('--')+1:]; names=a[0].split(','); W=int(a[1]); S=int(a[2]); tag=a[3]; out=os.path.dirname(os.path.abspath(__file__))
def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s=bpy.context.scene; s.render.engine='CYCLES'
    p=bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type='OPTIX'; p.get_devices()
    for d in p.devices: d.use = d.type=='OPTIX'
    c=s.cycles; c.device='GPU'; c.samples=S; c.use_adaptive_sampling=True; c.adaptive_threshold=.02; c.use_denoising=True; c.denoiser='OPENIMAGEDENOISE'; c.max_bounces=6; c.sample_clamp_indirect=4
    r=s.render; r.resolution_x=W; r.resolution_y=W*9//16; r.dither_intensity=1.5; r.image_settings.file_format='PNG'
    s.view_settings.view_transform='AgX'
    return s
def lin(h): return [((int(h[i:i+2],16)/255+.055)/1.055)**2.4 if int(h[i:i+2],16)>10 else int(h[i:i+2],16)/255/12.92 for i in (1,3,5)]+[1]
def look(s,name):
    try: s.view_settings.look=name
    except Exception as e: print('look',e)
def mat(col,rough=.45,coat=0,sss=0,metal=0,sheen=0):
    m=bpy.data.materials.new('m'); m.use_nodes=True; b=next(n for n in m.node_tree.nodes if n.type=='BSDF_PRINCIPLED'); i=b.inputs
    i['Base Color'].default_value=lin(col); i['Roughness'].default_value=rough; i['Metallic'].default_value=metal; i['Coat Weight'].default_value=coat; i['Coat Roughness'].default_value=.25
    if sss: i['Subsurface Weight'].default_value=sss; i['Subsurface Radius'].default_value=(1,.35,.2); i['Subsurface Scale'].default_value=.35
    if sheen: i['Sheen Weight'].default_value=sheen
    return m
def world(s,col,k=1):
    w=bpy.data.worlds.new('w'); s.world=w; w.use_nodes=True; b=next(n for n in w.node_tree.nodes if n.type=='BACKGROUND'); b.inputs[0].default_value=lin(col); b.inputs[1].default_value=k
def area(loc,to,size,col,e,sy=None):
    l=bpy.data.lights.new('a','AREA'); l.energy=e; l.color=lin(col)[:3]; l.size=size
    if sy: l.shape='RECTANGLE'; l.size_y=sy
    o=bpy.data.objects.new('a',l); bpy.context.collection.objects.link(o); o.location=loc; o.rotation_euler=(Vector(to)-Vector(loc)).to_track_quat('-Z','Y').to_euler(); o.visible_camera=False; return o
def cam(s,loc,to,lens,f=None,focus=None):
    c=bpy.data.cameras.new('c'); c.lens=lens; o=bpy.data.objects.new('c',c); bpy.context.collection.objects.link(o); o.location=loc; o.rotation_euler=(Vector(to)-Vector(loc)).to_track_quat('-Z','Y').to_euler(); s.camera=o
    if f: c.dof.use_dof=True; c.dof.aperture_fstop=f; c.dof.focus_distance=(Vector(focus or to)-Vector(loc)).length
def grid(x0,x1,y0,y1,nx,ny,fn,m):
    X,Y=np.meshgrid(np.linspace(x0,x1,nx),np.linspace(y0,y1,ny)); Z=fn(X,Y); v=np.stack([X,Y,Z],-1).reshape(-1,3).astype(np.float32)
    i=(np.arange(ny-1)[:,None]*nx+np.arange(nx-1)).ravel(); q=np.stack([i,i+1,i+nx+1,i+nx],-1).astype(np.int32)
    me=bpy.data.meshes.new('g'); me.vertices.add(len(v)); me.vertices.foreach_set('co',v.ravel()); me.loops.add(q.size); me.loops.foreach_set('vertex_index',q.ravel()); me.polygons.add(len(q)); me.polygons.foreach_set('loop_start',np.arange(0,q.size,4,dtype=np.int32)); me.update(calc_edges=True); me.polygons.foreach_set('use_smooth',np.ones(len(q),bool)); me.materials.append(m)
    o=bpy.data.objects.new('g',me); bpy.context.collection.objects.link(o); return o
def stone(loc,sc,rot,m,p=2.3):
    n=220; u=np.linspace(0,2*np.pi,n,endpoint=False); t=np.linspace(0,np.pi,n//2); U,T=np.meshgrid(u,t); e=2/p; sg=lambda x: np.sign(x)*np.abs(x)**e
    x=sg(np.sin(T))*sg(np.cos(U)); y=sg(np.sin(T))*sg(np.sin(U)); z=sg(np.cos(T)); k=1+.05*np.sin(1.3*x+.7)+.04*np.cos(1.7*y+x)
    v=np.stack([x*k*sc[0],y*k*sc[1],z*sc[2]],-1).reshape(-1,3); f=[(j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n,(j+1)*n+i) for j in range(n//2-1) for i in range(n)]
    me=bpy.data.meshes.new('s'); me.from_pydata(v.tolist(),[],f); me.polygons.foreach_set('use_smooth',[True]*len(f)); me.materials.append(m); o=bpy.data.objects.new('s',me); bpy.context.collection.objects.link(o); o.location=loc; o.rotation_euler=[math.radians(q) for q in rot]; return o
def groove():
    s=reset(); look(s,'AgX - Medium High Contrast'); world(s,'#071A2E',.3)
    def z(X,Y):
        r=np.hypot(X,Y); w=.5+.5*np.cos(2*np.pi*r/1.15); return .36*w**.85*np.clip(r/1.1,.35,1)+.016*r*r
    grid(-11,11,-11,11,1500,1500,z,mat('#0B4A58',.36,.45))
    area((8,8,3.0),(0,0,.4),3,'#FF4A1C',2300,8); area((-8,3,5),(0,0,0),6,'#12B8C4',800); area((0,-8,7),(0,0,0),6,'#4A3BFF',420)
    cam(s,(-3.8,-8.4,5.6),(0,0,.2),40,2.4,(-.4,-1.6,.3)); return s  # aimed at the rings' centre: symmetrical
def backdrop(y,stops,z0,z1):
    m=bpy.data.materials.new('b'); m.use_nodes=True; t=m.node_tree; t.nodes.clear(); o=t.nodes.new('ShaderNodeOutputMaterial'); e=t.nodes.new('ShaderNodeEmission'); r=t.nodes.new('ShaderNodeValToRGB'); g=t.nodes.new('ShaderNodeNewGeometry'); x=t.nodes.new('ShaderNodeSeparateXYZ'); q=t.nodes.new('ShaderNodeMapRange')
    q.inputs[1].default_value=z0; q.inputs[2].default_value=z1; L=t.links.new; L(g.outputs['Position'],x.inputs[0]); L(x.outputs[2],q.inputs[0]); L(q.outputs[0],r.inputs[0]); L(r.outputs[0],e.inputs[0]); L(e.outputs[0],o.inputs[0])
    c=r.color_ramp; c.interpolation='EASE'
    while len(c.elements)<len(stops): c.elements.new(.5)
    for k,(a,h) in enumerate(stops): c.elements[k].position=a; c.elements[k].color=lin(h)
    me=bpy.data.meshes.new('b'); me.from_pydata([(-40,y,-20),(40,y,-20),(40,y,20),(-40,y,20)],[],[(0,1,2,3)]); me.materials.append(m); ob=bpy.data.objects.new('ground',me); bpy.context.collection.objects.link(ob)
def stones():
    s=reset(); look(s,'AgX - Medium High Contrast'); world(s,'#0B0A24',.35)
    backdrop(12,[(0,'#C2401F'),(.3,'#6E1838'),(.62,'#251040'),(1,'#070818')],-4.5,9)
    stone((-3.6,.4,-3.1),(5.4,3.2,2.3),(0,6,12),mat('#15112E',.5,.15)); stone((5.4,1.6,-3.0),(4.6,3,2.2),(0,-8,-8),mat('#1D0F2E',.5,.15)); stone((4.3,.6,-.02),(2.5,2.1,.86),(0,-3,20),mat('#2A1238',.5,.15)); stone((4.55,.5,1.36),(1.3,1.2,.54),(0,5,0),mat('#3A1838',.5,.15))
    area((5,10,7),(1,0,0),10,'#FF7A3A',3000); area((-9,9,4),(-1,0,-1),9,'#FF2E6B',1800); area((-6,-9,8),(0,0,0),12,'#3A4BFF',420)
    cam(s,(0,-15,1.3),(0,0,.1),42); return s
def raked():
    s=reset(); look(s,'AgX - Medium High Contrast'); world(s,'#06251F',.35); cx,cy,R=2.3,1.0,1.55
    def z(X,Y):
        x=(X-cx)*.82; y=Y-cy; r2=np.maximum(x*x+y*y,.35); psi=y*(1-R*R/np.maximum(r2,R*R)); far=np.clip((np.sqrt(r2)-R)/.7,0,1); far=far*far*(3-2*far); w=.5+.5*np.cos(2*np.pi*psi/.62+.6*np.sin(X*.35)); return .15*w**.85*far+.12*np.sin(X*.3+.5)*np.sin(Y*.35)
    g=grid(-12,13,-8,13,2000,1700,z,mat('#1E6B52',.6,.1)); g.name='ground'; stone((cx,cy,.36),(1.72,1.4,.98),(0,4,14),mat('#0A0D10',.24,.6))
    area((9,8,3.0),(1,0,0),3.5,'#FFA02E',2300,7); area((-9,6,5),(0,0,0),6,'#0FB89A',800); area((-3,-7,8),(2,1,0),7,'#FF7A3A',180)
    cam(s,(-1.6,-9.2,6.3),(.75,.55,0),44); return s
def depth(s):
    c=s.camera; f=c.matrix_world.to_3x3()@Vector((0,0,-1)) if False else (c.rotation_euler.to_matrix()@Vector((0,0,-1))); f.z=0; f.normalize(); c.data.dof.use_dof=False
    m=bpy.data.materials.new('d'); m.use_nodes=True; t=m.node_tree; t.nodes.clear(); N=t.nodes.new; L=t.links.new; g=N('ShaderNodeNewGeometry'); a=N('ShaderNodeVectorMath'); a.operation='SUBTRACT'; a.inputs[1].default_value=c.location; b=N('ShaderNodeVectorMath'); b.operation='DOT_PRODUCT'; b.inputs[1].default_value=f; q=N('ShaderNodeMath'); q.operation='DIVIDE'; q.inputs[1].default_value=40; e=N('ShaderNodeEmission'); o=N('ShaderNodeOutputMaterial')
    L(g.outputs['Position'],a.inputs[0]); L(a.outputs[0],b.inputs[0]); L(b.outputs['Value'],q.inputs[0]); L(q.outputs[0],e.inputs[0]); L(e.outputs[0],o.inputs[0])
    for ob in list(bpy.data.objects):
        if ob.type=='MESH': ob.data.materials.clear(); ob.data.materials.append(m)
        elif ob.type=='LIGHT': bpy.data.objects.remove(ob)
    s.world=None; s.view_settings.view_transform='Raw'; s.view_settings.look='None'; s.cycles.use_denoising=False; s.cycles.samples=1; s.cycles.pixel_filter_type='BOX'; s.cycles.filter_width=.01; s.render.dither_intensity=0; s.render.image_settings.color_depth='16'; s.render.image_settings.color_mode='BW'
for n in names:
    s=globals()[n]()
    if tag=='-depth': depth(s)
    s.render.filepath=os.path.join(out,f'{n}{tag}.png'); bpy.ops.render.render(write_still=True); print('DONE',n,tag)
