// Run with Node 24: node --experimental-transform-types tests/reference/generate.mjs <upstream checkout>
// Executes the pinned upstream builders, never OpenShark's encoder or a HID transport.
import { registerHooks } from 'node:module';
import { existsSync, writeFileSync } from 'node:fs';
import { resolve, dirname, extname } from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
const commit = '247eda6153bd517e953f7505a133d43f923fe32f';
const checkout = resolve(process.argv[2] ?? '.reference/haruka-driver');
if (execFileSync('git', ['-c', `safe.directory=${checkout}`, '-C', checkout, 'rev-parse', 'HEAD'], {encoding:'utf8'}).trim() !== commit)
  throw new Error('Upstream commit differs from the reviewed protocol authority');
if (execFileSync('git', ['-c', `safe.directory=${checkout}`, '-C', checkout, 'status', '--porcelain', '--', 'src'], {encoding:'utf8'}).trim())
  throw new Error('Upstream source is modified');
registerHooks({resolve(specifier, context, next) {
  if (specifier.startsWith('.') && context.parentURL) {
    const file = fileURLToPath(new URL(specifier, context.parentURL));
    const candidate = extname(file) === '.js' ? file.slice(0,-3)+'.ts' : file+'.ts';
    if (existsSync(candidate)) return next(pathToFileURL(candidate).href, context);
  }
  return next(specifier, context);
}});
const upstream = path => import(pathToFileURL(resolve(checkout,'src',path)).href);
const {DpiBuilder} = await upstream('protocols/DpiBuilder.ts');
const {LightingSettingsBuilder} = await upstream('protocols/LightingSettingsBuilder.ts');
const {PollingRateBuilder} = await upstream('protocols/PollingRateBuilder.ts');
const {ProfileSettingsBuilder} = await upstream('protocols/ProfileSettingsBuilder.ts');
const {ButtonMappingBuilder} = await upstream('protocols/ButtonMappingBuilder.ts');
const {SlotButton} = await upstream('structures/SlotButton.ts');
const {MacroBuilder} = await upstream('protocols/MacroBuilder.ts');
const {handleMacroResponse} = await upstream('handles/hadleMacroResponse.ts');
const {default: MacroAction} = await upstream('structures/MacroAction.ts');
const {ConnectionMode} = await upstream('types.ts');
const rgb = v => ({r:v[0],g:v[1],b:v[2]});
const cases = [];
function add(label, config, builder) {
  cases.push({label, config,
    wireless:Array.from(builder.build(ConnectionMode.Wireless)),
    wired:Array.from(builder.build(ConnectionMode.Wired))});
}
const defaults = {dpi:[800,1600,2400,3200,5000,22000,0,0],stage:1,active_stages:63,
  stage_colors:[[255,0,0],[0,255,0],[0,0,255],[255,255,0],[0,255,255],[255,0,255],[255,64,0],[255,255,255]],
  indicator:3,profile:1,profile_count:1,angle_snap:false,ripple:true};
function dpi(config) {
  const c={...defaults,...config};
  return new DpiBuilder({profileId:c.profile,angleSnap:c.angle_snap,rippleControl:c.ripple,
    activeStages:c.active_stages,currentStage:c.stage+1,dpiValues:c.dpi,dpiColors:c.stage_colors.map(rgb),dpiIndicatorMode:c.indicator});
}
const values=[...Array.from({length:200},(_,i)=>(i+1)*50),...Array.from({length:150},(_,i)=>10100+i*100)];
for (const [i,value] of values.entries()) {
  const slot=i%8, config={dpi:Array(8).fill(800),stage:slot,active_stages:255};
  config.dpi[slot]=value;
  add(`dpi-${value}-slot-${slot}`,config,dpi(config));
}
for (let mask=1;mask<=255;mask++) {
  const stage=Math.floor(Math.log2(mask));
  const config={active_stages:mask,stage,dpi:Array(8).fill(800)};
  add(`dpi-mask-${mask}`,config,dpi(config));
}
for (let stage=0;stage<8;stage++) for (const indicator of [1,2,3]) for (const angle_snap of [false,true]) for(const ripple of [false,true]) {
  const config={dpi:[50,10000,10100,12000,12100,23900,24000,25000],active_stages:255,stage,indicator,angle_snap,ripple,
    stage_colors:Array.from({length:8},(_,i)=>[i,255-i,i*31])};
  add(`dpi-controls-${stage}-${indicator}-${angle_snap}-${ripple}`,config,dpi(config));
}
function lighting(config) {
  const c={profile:1,mode:0,speed:3,brightness:8,rgb:[0,255,0],sleep:0.5,deep_sleep:10,debounce:8,...config};
  return new LightingSettingsBuilder({profileId:c.profile,lightMode:c.mode,ledSpeed:c.speed,brightnessLevel:c.brightness,
    rgb:rgb(c.rgb),sleepTime:c.sleep,deepSleepTime:c.deep_sleep,keyResponse:c.debounce});
}
for (const [field,values] of Object.entries({mode:[0,1,2,3,4,5,6],speed:[1,2,3,4,5],brightness:[1,2,3,4,5,6,7,8],
  sleep:Array.from({length:60},(_,i)=>(i+1)/2),deep_sleep:Array.from({length:60},(_,i)=>i+1),debounce:Array.from({length:24},(_,i)=>4+i*2),rgb:[[0,0,0],[255,255,255],[12,34,56]]}))
  for(const value of values) {const c={[field]:value};add(`lighting-${field}-${value}`,c,lighting(c));}
for(let profile=1;profile<=5;profile++) {
  for(const polling of [125,250,500,1000]) add(`polling-${profile}-${polling}`,{profile,profile_count:5,polling},new PollingRateBuilder({profileId:profile,rate:polling}));
  for(let count=profile;count<=5;count++) add(`profile-${profile}-${count}`,{profile,profile_count:count},new ProfileSettingsBuilder({currentProfileId:profile,maxProfileCount:count}));
}
const actions=[1,2,3,4,5,6,7,8,9,10,13,14,15,16,17,18,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,40,41,48,52,53,54];
const defaultButtons=Array.from({length:18},()=>[1,0,0]);
for(const [slot,action] of [[0,2],[1,3],[2,4],[5,13],[6,6],[7,5],[16,9],[17,10]])defaultButtons[slot]=[action,0,0];
for(let slot=0;slot<18;slot++)for(const action of actions) {
  const buttons=defaultButtons.map(x=>[...x]);buttons[slot]=[action,3,4];
  const b=new ButtonMappingBuilder();buttons.forEach((v,i)=>b.setButton(i+1,new SlotButton(...v)));
  add(`button-${slot}-${action}`,{buttons},b);
}
const macros=[];
for(const mode of [0,1,2])for(const id of [0,1,255])for(const delay of [10,1270,1280,50000])for(const release of [false,true]) {
  const m={id,name:'Test é',mode,loops:255,rgb:[1,2,3],actions:[{key:0xf1,release,delay}]};
  const b=new MacroBuilder({id,type:mode,loopTimes:m.loops,name:m.name,macroGunRGB:rgb(m.rgb),actions:m.actions.map(a=>new MacroAction({button:a.key,direction:a.release?128:0,delay:a.delay}))});
  macros.push({macro:m,pages:b.build(ConnectionMode.Wireless).map(p=>Array.from(p))});
}
for(const count of [0,17,18,47,48,50]) {
  const m={id:4,name:'page boundary',mode:0,loops:1,rgb:[0,0,0],actions:Array.from({length:count},(_,i)=>({key:4+i,release:!!(i%2),delay:10}))};
  const b=new MacroBuilder({id:m.id,type:m.mode,loopTimes:1,name:m.name,macroGunRGB:rgb(m.rgb),actions:m.actions.map(a=>new MacroAction({button:a.key,direction:a.release?128:0,delay:a.delay}))});
  macros.push({macro:m,pages:b.build(ConnectionMode.Wireless).map(p=>Array.from(p))});
}
for(const c of macros) {
  const m=c.macro,p=c.pages,b=new Uint8Array(131);
  b.set([9,131,m.id,m.mode,...m.rgb,m.loops]);
  b.set(new TextEncoder().encode(m.name),8);b[28]=p[0][29];
  b.set([...p[0].slice(30),...p[1].slice(4),...p[2].slice(4,10)],29);
  const sum=b.slice(3,129).reduce((a,v)=>a+v,0);b[129]=sum&255;b[130]=sum>>8;
  // Synthetic read framing is independently accepted and reconstructed by upstream.
  assert.deepEqual(handleMacroResponse(b).build(ConnectionMode.Wireless).map(p=>Array.from(p)),p);
  c.response=Array.from(b);
}
writeFileSync(resolve(dirname(fileURLToPath(import.meta.url)),'haruka-247eda6.json'),JSON.stringify({commit,cases,macros})+'\n');
console.log(`Generated ${cases.length} settings and ${macros.length} macro fixtures from ${commit}`);
