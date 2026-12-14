import * as T from 'three';
import {GLTFLoader} from './loaders/GLTFLoader.js';
import {OrbitControls} from './OrbitControls.js';
// The query string only chooses labels. The character lives in the Rust session.
const english = new URLSearchParams(location.search).get('lang') === 'en';
const strings = {
  "Sculta · 人物工作台": "Sculta · Human Studio",
  "人物工作台": "Human Studio",
  "本机连接": "Local",
  "撤销": "Undo",
  "重做": "Redo",
  "导出 GLB": "Export GLB",
  "退出": "Exit",
  "选择人物": "Character",
  "新建 MPFB": "New MPFB",
  "导入文件": "Import file",
  "打开内置角色": "Open character",
  "可导入独立 GLB 或直立的 Y 轴向上 OBJ。打开新角色前请先导出当前作品。": "Import a standalone GLB or an upright Y-up OBJ. Export your work before switching characters.",
  "形体与五官": "Body and face",
  "体型": "Build",
  "比例": "Proportions",
  "五官": "Face",
  "应用调整": "Apply",
  "恢复参数": "Reset sliders",
  "新建 MPFB 人物后可调整。添加动作前请完成捏人。": "Start an MPFB character. Finish shaping before adding motion.",
  "先选择一个人物": "Choose a character",
  "可从左侧新建、导入或打开内置角色": "Create, import or pick a character on the left",
  "Y ↑　/　透视视图": "Y ↑  /  Perspective",
  "适配视图": "Frame",
  "骨骼": "Bones",
  "线框": "Wire",
  "权重色": "Weights",
  "自动绑定": "Auto-rig",
  "自动判断": "Detect pose",
  "A 姿势": "A-pose",
  "T 姿势": "T-pose",
  "绑定骨骼": "Bind rig",
  "外部网格需面朝 +Z，完成后请检查肩、手及髋部。": "Face +Z. Review the shoulders, hands and hips after fitting.",
  "权重画笔": "Skin weights",
  "等待绑定": "Bind a rig first",
  "增加": "Add",
  "减弱": "Subtract",
  "替换": "Set",
  "平滑": "Smooth",
  "擦除": "Erase",
  "左右镜像": "Mirror X",
  "开始绘制": "Paint",
  "检查权重": "Check weights",
  "左键拖动画笔，右键旋转，滚轮缩放。每笔都可撤销。": "Drag to paint, right-drag to rotate, scroll to zoom. Each stroke can be undone.",
  "动作重定向": "Retarget motion",
  "按比例移动": "Scale motion",
  "原地": "In place",
  "固定根部": "Fixed root",
  "套用动作": "Apply clip",
  "播放": "Play",
  "正在连接本机 Sculta…": "Connecting to Sculta…",
  "本机运行　·　关闭前请导出": "Local only · Export before exiting",
  "内置角色": "Characters",
  "骨架": "Rig",
  "姿势": "Pose",
  "选择关节": "Joint",
  "笔刷": "Brush",
  "搜索动作名或编号": "Find clip by name or ID",
  "搜索动作": "Find motion",
  "源动作": "Source clip",
  "位移": "Root motion",
  "播放片段": "Clip",
  "播放位置": "Playback position",
  "身高（厘米）": "Height (cm)",
  "体型倾向　女 → 男": "Body type · female → male",
  "成年 → 年长": "Adult → older",
  "肌肉": "Muscle",
  "体重": "Weight",
  "身体比例": "Body proportions",
  "肩宽": "Shoulder width",
  "腰围": "Waist",
  "胯宽": "Hip width",
  "躯干宽度": "Torso width",
  "躯干厚度": "Torso depth",
  "胸围": "Chest",
  "颈围": "Neck girth",
  "颈长": "Neck length",
  "大腿长度": "Thigh length",
  "小腿长度": "Calf length",
  "上臂长度": "Upper arm length",
  "前臂长度": "Forearm length",
  "上臂肌肉": "Biceps",
  "腿部肌肉": "Thigh muscle",
  "脸宽": "Face width",
  "脸长": "Face height",
  "眼睛大小": "Eye size",
  "鼻宽": "Nose width",
  "鼻部突出": "Nose projection",
  "鼻长": "Nose length",
  "下颌宽度": "Jaw width",
  "下巴高度": "Chin height",
  "嘴宽": "Mouth width",
  "嘴唇厚度": "Lip thickness",
  "面颊": "Cheeks",
  "颧骨": "Cheekbones",
  "耳朵大小": "Ear size",
  "浏览器未启用 WebGL 2，请打开硬件加速。": "WebGL 2 is unavailable. Check browser hardware acceleration.",
  "笔刷半径 × 身高": "Brush radius × height",
  "力度": "Strength",
  "目标值": "Target value",
  "结束绘制": "Stop painting",
  "MCP 同步编辑": "MCP linked",
  "独立会话": "Standalone",
  " 顶点  /  ": " vertices  /  ",
  " 关节": " joints",
  "调整滑块后点击“应用调整”。已绑定的人物将同步更新关节。": "Click Apply after moving sliders. Bound joints will refit.",
  "仅 MPFB 基础人物可捏人，套用动作后可撤销到调整前。": "Shape an MPFB base before adding clips. Undo a clip to keep shaping.",
  "片段 ": "Clip ",
  "已应用": "Applied",
  "暂停": "Pause",
  "已新建 MPFB 人物": "New MPFB character",
  "角色已载入": "Character loaded",
  "模型已载入": "Mesh loaded",
  "体型与关节已更新": "Shape and joints updated",
  "已重置滑块，点击应用调整后生效": "Sliders reset. Click Apply to commit.",
  "已拟合，平均表面距离为身高的 ": "Mean surface distance as a percentage of height is ",
  "%。请检查关节。": "%. Review the joints.",
  "已按 MPFB 标记点绑定，使用原生顶点权重。": "Bound with MPFB landmarks and authored weights.",
  "已绑定 ": "Bound ",
  " 个关节": " joints",
  "已检查 ": "Checked ",
  " 个顶点，异常 ": " vertices, invalid weights ",
  " 个，最大权重和误差 ": ", maximum sum error ",
  "已撤销": "Undone",
  "已重做": "Redone",
  "未导出的编辑将丢失。确定要关闭本地工作台？": "Unexported changes will be lost. Exit the local studio?",
  "工作台已关闭，可关闭此页。": "Studio stopped. You can close this tab.",
  "匹配 ": "Matched ",
  " 个关节 · ": " joints · ",
  " 秒": " s",
  " 已加入，点击播放预览": " added. Click Play to preview.",
  "权重已归一化 · ": "Weights normalized · ",
  " 次顶点更新": " vertex updates",
  "已连接 Sculta · ": "Sculta connected · ",
  " 个内置人形 · ": " characters · ",
  " 条动作和姿势源": " motion and pose sources",
  "工作台已断开": "Studio disconnected",
  "已同步 MCP 编辑": "MCP changes synced",
  "已同步其他窗口": "Changes synced",
  "连接中断": "Disconnected",
  "本地编辑会话已断开。": "Local session disconnected."
};
const tr = label => english ? (strings[label] ?? label) : label;
const language = document.getElementById('lang');
if (english) {
  document.documentElement.lang = 'en';
  language.textContent = '中文';
  const nodes = document.createTreeWalker(document, NodeFilter.SHOW_TEXT);
  while (nodes.nextNode()) {
    const el = nodes.currentNode, key = el.data.trim();
    if (Object.hasOwn(strings,key)) el.data = el.data.replace(key, strings[key]);
  }
  for (const attr of ['aria-label','placeholder']) {
    for (const el of document.querySelectorAll('['+attr+']')) {
      el.setAttribute(attr,tr(el.getAttribute(attr)));
    }
  }
}
language.onclick = () => { location.search = english ? '?lang=zh' : '?lang=en'; };
const $=s=>document.getElementById(s),canvas=$('view');
let revision=0,linked=false,stopped=false,busy=false, state=null, current=null, mixer,helper,grid,clips=[],takes=[],act,playing=false,wr=false,showBones=false,heat=false,painting=false,strokes=[],hold=false;
const say=s=>{$('msg').textContent=s;$('msg').title=s};
function error(e){say(String(e.message||e));$('error').textContent=$('msg').textContent;$('error').hidden=false}
window.addEventListener('unhandledrejection',e=>error(e.reason));
try{if(!canvas.getContext('webgl2',{alpha:true,antialias:true}))throw Error(tr('浏览器未启用 WebGL 2，请打开硬件加速。'))}catch(e){error(e);throw e}
const r=new T.WebGLRenderer({canvas,alpha:true,antialias:true,preserveDrawingBuffer:false});
r.setPixelRatio(Math.min(2,devicePixelRatio));
const scene=new T.Scene(),cam=new T.PerspectiveCamera(34,1,.005,5000),ctl=new OrbitControls(cam,canvas);
cam.position.set(0,1,4);ctl.target.set(0,1,0);ctl.enableDamping=true;
const key=new T.DirectionalLight(0xfff4e8,2.3);key.position.set(3,5,4);
const rim=new T.DirectionalLight(0xc4dbff,1.6);rim.position.set(-3,2,-3);
scene.add(new T.HemisphereLight(0xe4f4ff,0x9badba,1.55),key,rim);
new ResizeObserver(()=>{const w=canvas.clientWidth,h=canvas.clientHeight;if(!w||!h)return;r.setSize(w,h,false);cam.aspect=w/h;cam.updateProjectionMatrix()}).observe(canvas);
async function request(path,data){
 const res=await fetch('./'+path,{method:'POST',headers:{'Content-Type':'application/octet-stream','X-Sculta':'studio','X-Revision':String(revision)},body:data});
 if(!res.ok)throw Error(await res.text());return res.json()
}
function rpc(tool,args){return request('rpc',JSON.stringify({tool,args}))}
const human=(action,args={})=>rpc('human',{action,...args});
function options(sel,items,reset=''){
 sel.replaceChildren(...items.map(([v,label])=>new Option(label,v)));
 if(items.some(p=>p[0]===reset))sel.value=reset
}
function range(host,id,title,min,max,step,init){
 const box=document.createElement('div');box.innerHTML='<label class="label" for="'+id+'"><span>'+title+'</span><output></output></label><input id="'+id+'" type="range">';
 const x=box.lastElementChild;Object.assign(x,{min,max,step,value:init});x.oninput=()=>box.querySelector('output').value=x.value;x.oninput();host.append(box);return x
}
const shapes=[
 {height_cm:tr('身高（厘米）'),gender:tr('体型倾向　女 → 男'),age:tr('成年 → 年长'),muscle:tr('肌肉'),weight:tr('体重'),proportions:tr('身体比例'),shoulders:tr('肩宽'),waist:tr('腰围'),hips:tr('胯宽')},
 {torso_width:tr('躯干宽度'),torso_depth:tr('躯干厚度'),chest:tr('胸围'),neck:tr('颈围'),neck_length:tr('颈长'),leg_length:tr('大腿长度'),calf_length:tr('小腿长度'),arm_length:tr('上臂长度'),forearm_length:tr('前臂长度'),biceps:tr('上臂肌肉'),thighs:tr('腿部肌肉')},
 {face_width:tr('脸宽'),face_height:tr('脸长'),eyes:tr('眼睛大小'),nose_width:tr('鼻宽'),nose_depth:tr('鼻部突出'),nose_length:tr('鼻长'),jaw:tr('下颌宽度'),chin:tr('下巴高度'),mouth:tr('嘴宽'),lips:tr('嘴唇厚度'),cheeks:tr('面颊'),cheekbones:tr('颧骨'),ears:tr('耳朵大小')}];
let params={height_cm:172},tab=0;
function sliders(){
 $('sliders').replaceChildren();
 for(const [k,label] of Object.entries(shapes[tab])){
  const h=k==='height_cm',x=range($('sliders'),'s-'+k,label,h?120:k==='age'?0:-1,h?230:1,h?1:.01,params[k]??0);
  x.addEventListener('input',()=>params[k]=Number(x.value));x.disabled=!!state&&(state.source!=='mpfb'||state.clips.length>0)
 }
}
Array.from($('tabs').children).forEach((btn,i)=>btn.onclick=()=>{tab=i;for(const s of $('tabs').children)s.classList.toggle('on',s===btn);sliders()});
sliders();
range($('brushes'),'radius',tr('笔刷半径 × 身高'),.005,.18,.005,.045);
range($('brushes'),'strength',tr('力度'),.01,1,.01,.35);
range($('brushes'),'amount',tr('目标值'),0,1,.01,1);
const loader=new GLTFLoader(),paintMaterial=new T.MeshBasicMaterial({vertexColors:true,side:T.DoubleSide}),pal=['#233964','#2fa7df','#22cb8d','#f3cb54','#ea5138'].map(c=>new T.Color(c));
function geos(f){current?.traverse(o=>{if(o.isMesh)f(o)})}
function dispose(){
 if(helper){scene.remove(helper);helper.dispose();helper=null}
 mixer?.stopAllAction();
 if(current){scene.remove(current);geos(o=>{o.geometry.dispose();for(const m of [o.userData.original].flat()){if(!m)continue;for(const x of Object.values(m))if(x?.isTexture)x.dispose();m.dispose()}})}
 current=null;act=null;takes=[];playing=false
}
function updateView(){
 if(helper)helper.visible=showBones;
 for(const [k,v]of [['wire',wr],['bones',showBones],['heat',heat],['paint',painting]])$(k).classList.toggle('on',v);
 $('paint').textContent=painting?tr('结束绘制'):tr('开始绘制');
 geos(o=>{
  if(!o.userData.original)o.userData.original=o.material;
  const g=o.geometry,j=g.getAttribute('skinIndex'),w=g.getAttribute('skinWeight'),slot=o.userData.slotMap?.indexOf($('joint').value)??o.skeleton?.bones.findIndex(x=>x.name===$('joint').value);
  if(heat&&j&&w&&slot>=0){
   const col=new T.Float32BufferAttribute(new Float32Array(j.count*3),3),color=new T.Color();
   for(let i=0;i<j.count;i++){
    let v=0;for(let k=0;k<4;k++)if(j.getComponent(i,k)===slot)v+=w.getComponent(i,k);
    const n=Math.min(3.9999,Math.max(0,v*4)),k=Math.floor(n);color.copy(pal[k]).lerp(pal[k+1],n-k);col.setXYZ(i,color.r,color.g,color.b)
   }
   g.setAttribute('color',col);o.material=paintMaterial
  }else{o.material=o.userData.original}
  o.material.wireframe=wr
 })
}
function fit(){
 if(!state)return;
 const [lo,hi]=state.bounds.map(a=>new T.Vector3(...a)),c=lo.clone().lerp(hi,.5),size=hi.clone().sub(lo),h=Math.max(.01,size.y);
 const dist=Math.max(h,size.x/cam.aspect)*2.05+size.z*.45;
 cam.position.copy(c).add(new T.Vector3(0,.025*h,dist));cam.near=.001*h;cam.far=100*h;cam.updateProjectionMatrix();ctl.target.copy(c);ctl.update();
 if(grid){scene.remove(grid);grid.dispose()}
 grid=new T.GridHelper(h*3,30,0x658382,0x46585f);grid.position.set(c.x,lo.y-.0001,c.z);scene.add(grid)
}
async function fresh(reframe=false){
 const st=await human('status');state=st.character;revision=st.revision;linked=st.linked;$('location').textContent=linked?tr('MCP 同步编辑'):tr('独立会话');$('undo').disabled=!st.undo;$('redo').disabled=!st.redo;
 const bound=!!state?.joints,canShape=state?.source==='mpfb'&&!state.clips.length;
 $('save').disabled=!state;$('shape').disabled=!canShape;$('bind').disabled=!state||bound;
 for(const id of ['joint','paint','bones','heat','check','retarget'])$(id).disabled=!bound;
 if(!state){
  dispose();if(grid){scene.remove(grid);grid.dispose();grid=null}
  $('empty').hidden=false;$('playbox').hidden=true;$('readout').textContent=tr('Y ↑　/　透视视图');
  $('coverage').textContent='';$('hint').textContent=tr('新建 MPFB 人物后可调整。添加动作前请完成捏人。');
  options($('joint'),[['',tr('等待绑定')]]);sliders();return
 }
 if(!state.clips.length)$('coverage').textContent='';
 if(!bound)$('fitNote').textContent=tr('外部网格需面朝 +Z，完成后请检查肩、手及髋部。');
 const model=await fetch('./model.glb');if(!model.ok)throw Error(await model.text());
 const imported=await loader.parseAsync(await model.arrayBuffer(),'');
 dispose();current=imported.scene;scene.add(current);current.updateMatrixWorld(true);$('empty').hidden=true;
 helper=new T.SkeletonHelper(current);helper.material.depthTest=false;helper.material.transparent=true;helper.renderOrder=10;scene.add(helper);
 if(!bound){showBones=false;heat=false;painting=false}
 if(canShape){params={height_cm:Math.round(state.height*100),...state.controls}}sliders()
 if(reframe)fit();
 $('readout').textContent=state.vertices.toLocaleString()+tr(' 顶点  /  ')+state.joints+tr(' 关节');
 $('hint').textContent=canShape?tr('调整滑块后点击“应用调整”。已绑定的人物将同步更新关节。'):tr('仅 MPFB 基础人物可捏人，套用动作后可撤销到调整前。');
 const chosen=$('joint').value;
 const map=bound?(await human('joints',{limit:200})).items:[];
 options($('joint'),map.map(e=>[e.joint,e.joint]),chosen||map.find(e=>/upperarm_l|LeftArm|upperarm01.L/.test(e.joint))?.joint);
 // Three sanitizes FBX namespace characters. Preserve the native order for the paint mask.
 geos(o=>{if(o.skeleton)o.userData.slotMap=map.map(e=>e.joint)});
 mixer=new T.AnimationMixer(current);takes=imported.animations;
 $('playbox').hidden=!takes.length;options($('takes'),takes.map((t,i)=>[String(i),t.name||tr('片段 ')+(i+1)]),String(takes.length-1));$('timeline').value='0';$('sec').textContent='0.0s';$('play').textContent=tr('播放');
 updateView()
}
async function run(f,reset=false,msg=tr('已应用')){
 if(busy)return;busy=true;$('error').hidden=true;
 try{const out=await f();await fresh(reset);say(typeof msg==='function'?msg(out):msg)}
 catch(e){error(e)}finally{busy=false}
}
function endPaint(){
 painting=false;hold=false;$('cursor').hidden=true;
 ctl.enabled=true;ctl.mouseButtons.LEFT=T.MOUSE.ROTATE;ctl.mouseButtons.RIGHT=T.MOUSE.PAN;updateView()
}
function pause(){playing=false;$('play').textContent=tr('播放')}
function rest(){pause();mixer?.stopAllAction();act=null;$('timeline').value='0'}
function selectTake(){if(!takes.length)return;endPaint();rest();act=mixer.clipAction(takes[Number($('takes').value)]);act.reset().play();mixer.update(0)}
$('takes').onchange=selectTake;
$('play').onclick=()=>{if(!act)selectTake();playing=!playing;$('play').textContent=playing?tr('暂停'):tr('播放')};
$('timeline').oninput=()=>{const x=Number($('timeline').value);pause();if(!act)selectTake();if(act){act.time=x*act.getClip().duration;mixer.update(0)}};
$('create').onclick=()=>{endPaint();run(()=>rpc('human_shape',{reset:true,controls:params}),true,tr('已新建 MPFB 人物'))};
$('open').onclick=()=>{endPaint();run(()=>human('open',{asset:$('assets').value}),true,tr('角色已载入'))};
$('file').onchange=()=>{const f=$('file').files[0];if(!f)return;endPaint();run(()=>request(f.name.toLowerCase().endsWith('.glb')?'import.glb':'import.obj',f),true,tr('模型已载入'));$('file').value=''};
$('shape').onclick=()=>run(()=>rpc('human_shape',{controls:params}),false,tr('体型与关节已更新'));
$('resetParams').onclick=()=>{params={height_cm:172};for(const group of shapes)for(const k in group)if(k!=='height_cm')params[k]=0;sliders();say(tr('已重置滑块，点击应用调整后生效'))};
$('bind').onclick=()=>run(async()=>{const out=await rpc('human_rig',{profile:$('profile').value,pose:$('pose').value});showBones=true;$('fitNote').textContent=out.review_fit?tr('已拟合，平均表面距离为身高的 ')+(out.mean_distance_over_height*100).toFixed(2)+tr('%。请检查关节。'):tr('已按 MPFB 标记点绑定，使用原生顶点权重。');return out},false,out=>tr('已绑定 ')+out.joints+tr(' 个关节'));
$('fit').onclick=fit;$('joint').onchange=()=>{heat=true;updateView()};
$('bones').onclick=()=>{showBones=!showBones;updateView()};$('wire').onclick=()=>{wr=!wr;updateView()};
$('heat').onclick=()=>{heat=!heat;updateView()};$('paint').onclick=()=>{if(painting){endPaint();return}rest();heat=true;painting=true;ctl.mouseButtons.LEFT=null;ctl.mouseButtons.RIGHT=T.MOUSE.ROTATE;updateView()};
$('check').onclick=async()=>{try{const v=await rpc('human_weights',{mode:'check'});say(tr('已检查 ')+v.vertices+tr(' 个顶点，异常 ')+v.invalid+tr(' 个，最大权重和误差 ')+v.max_sum_error.toExponential(2))}catch(e){error(e)}};
for(const key of ['undo','redo'])$(key).onclick=()=>{endPaint();run(()=>human(key),false,key==='undo'?tr('已撤销'):tr('已重做'))};
$('save').onclick=()=>{const link=document.createElement('a');link.href='./model.glb';link.download='Sculta-Human.glb';link.click()};
$('stop').onclick=async()=>{if(state&&!linked&&!confirm(tr('未导出的编辑将丢失。确定要关闭本地工作台？')))return;stopped=true;await request('stop','{}');r.setAnimationLoop(null);document.body.textContent=tr('工作台已关闭，可关闭此页。')};
function clipOptions(){
 const s=$('find').value.trim().toLowerCase(),values=clips.filter(e=>[e.zh,e.name,e.id,e.group].join(' ').toLowerCase().includes(s)).map(e=>[e.id,(english?e.id.replaceAll('-', ' '):(e.zh||e.name))+' · '+e.id]);
 options($('clips'),values,'walk')
}
$('find').oninput=clipOptions;
$('retarget').onclick=()=>{endPaint();heat=false;run(async()=>{const v=await rpc('human_retarget',{clip:$('clips').value,root_motion:$('motion').value});$('coverage').textContent=tr('匹配 ')+v.matched+' / '+v.target_joints+tr(' 个关节 · ')+v.duration.toFixed(2)+tr(' 秒');return v},false,v=>v.name+tr(' 已加入，点击播放预览'))};
const ray=new T.Raycaster();
function brushEvent(e){
 const box=canvas.getBoundingClientRect();const pt=new T.Vector2((e.clientX-box.left)/box.width*2-1,1-(e.clientY-box.top)/box.height*2);
 ray.setFromCamera(pt,cam);
 const hit=ray.intersectObjects(current.children,true).find(i=>i.object.isSkinnedMesh);
 const radius=Number($('radius').value)*state.height;
 $('cursor').hidden=!hit;
 if(!hit)return;
 const size=Math.max(6,box.height*radius/Math.max(.01,hit.distance*Math.tan(cam.fov*Math.PI/360)));
 Object.assign($('cursor').style,{width:size+'px',height:size+'px',left:e.clientX+'px',top:e.clientY+'px'});
 if(!hold||strokes.length>=200)return;
 const p=hit.object.worldToLocal(hit.point.clone());
 if(strokes.length&&p.distanceTo(new T.Vector3(...strokes[strokes.length-1].center))<radius*.25)return;
 strokes.push({mode:$('brushmode').value,joint:$('joint').value,center:p.toArray(),radius,strength:Number($('strength').value),value:Number($('amount').value),mirror:$('mirror').checked})
}
canvas.addEventListener('pointerdown',e=>{if(!painting||e.button!==0||busy)return;e.stopImmediatePropagation();canvas.setPointerCapture(e.pointerId);hold=true;strokes=[];brushEvent(e)},true);
canvas.addEventListener('pointermove',e=>{if(painting&&!busy)brushEvent(e)});
canvas.addEventListener('pointerleave',()=>{$('cursor').hidden=true});
canvas.addEventListener('pointerup',e=>{if(!hold)return;hold=false;e.stopImmediatePropagation();const batch=strokes;strokes=[];if(batch.length)run(()=>rpc('human_weights',{strokes:batch}),false,v=>tr('权重已归一化 · ')+v.vertex_updates+tr(' 次顶点更新'))},true);
canvas.addEventListener('pointercancel',()=>{hold=false;strokes=[]});
let last=performance.now();
r.setAnimationLoop(time=>{const dt=Math.min(.1,(time-last)*.001);last=time;if(playing)mixer?.update(dt);if(act){$('timeline').value=String(act.time/Math.max(.001,act.getClip().duration));$('sec').textContent=act.time.toFixed(1)+'s'}ctl.update();r.render(scene,cam)});
async function start(){
 const all=[];for(let i=0;i<600;i+=200){const x=await human('catalog',{limit:200,offset:i});all.push(...x.items);if(all.length>=x.total)break}
 const models=all.filter(e=>e.type==='人物'&&e.id!=='mp-base');
 options($('assets'),models.map(e=>[e.id,(english?e.id:(e.zh||e.name))+' · '+e.license]),'model');
 clips=all.filter(e=>['动作','动捕'].includes(e.type)||e.id.startsWith('pose-'));clipOptions();await fresh(true);say(tr('已连接 Sculta · ')+models.length+tr(' 个内置人形 · ')+clips.length+tr(' 条动作和姿势源'))
}
async function synchronize(){
 if(stopped)return;
 try{
  if(!document.hidden&&!busy&&!hold){
   const res=await fetch('./revision');if(!res.ok)throw Error(tr('工作台已断开'));
   const n=await res.json();
   if(!busy&&!hold&&n!==revision){endPaint();await run(()=>Promise.resolve(),true,linked?tr('已同步 MCP 编辑'):tr('已同步其他窗口'))}
  }
 }catch(e){if(!stopped){$('location').textContent=tr('连接中断');say(tr('本地编辑会话已断开。'))}}
 finally{if(!stopped)setTimeout(synchronize,1250)}
}
start().then(()=>setTimeout(synchronize,1250)).catch(error);

