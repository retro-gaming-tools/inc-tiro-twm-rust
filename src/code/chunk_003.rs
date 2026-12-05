#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_00436ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x436ef0); }
 let mut pc: u32 = 0x436ef0;
 loop { match pc {
 0x436ef0 => {
  { let v: u32 = cpu.r32(0x505594u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x436f02; continue; }
  pc = 0x436efb; continue;
 }
 0x436efb => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x436f02 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x436fa7; continue; }
  pc = 0x436f0e; continue;
 }
 0x436f0e => {
  { cpu.sub32(cpu.eax, 0x13u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x436fa7; continue; }
  pc = 0x436f17; continue;
 }
 0x436f17 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50491cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x436f4a; continue; }
  pc = 0x436f2a; continue;
 }
 0x436f2a => {
  { let v = 0x4c3c9cu32; cpu.push(v); }
  { let v = 0x1cdu32; cpu.push(v); }
  { let v = 0x4c3cdcu32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x436f43); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x436f4a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x504984u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.push(0x436f5f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x436fa0; continue; }
  pc = 0x436f65; continue;
 }
 0x436f65 => {
  { let v = 0x4c3c9cu32; cpu.push(v); }
  { let v = 0x1dbu32; cpu.push(v); }
  { let v = 0x4c3cd4u32; cpu.push(v); }
  cpu.push(0x436f79); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x504818u32; cpu.push(v); }
  cpu.push(0x436f87); f_00437180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x504818u32; cpu.push(v); }
  { let v = 0x4c3c10u32; cpu.push(v); }
  cpu.push(0x436f99); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x436fa0 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x436fa7 => {
  { let v = 0x4c3c9cu32; cpu.push(v); }
  { let v = 0x1c3u32; cpu.push(v); }
  { let v = 0x4c3cbcu32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x436fc0); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00436fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x436fd0); }
 let mut pc: u32 = 0x436fd0;
 loop { match pc {
 0x436fd0 => {
  { cpu.sub32(cpu.r32(0x505594u32), 0x2u32); }
  if !cpu.zf { pc = 0x436fdf; continue; }
  pc = 0x436fd9; continue;
 }
 0x436fd9 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x436fdf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x437096; continue; }
  pc = 0x436feb; continue;
 }
 0x436feb => {
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x437096; continue; }
  pc = 0x436ff4; continue;
 }
 0x436ff4 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50491cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x437096; continue; }
  pc = 0x43700b; continue;
 }
 0x43700b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x43704c; continue; }
  pc = 0x437014; continue;
 }
 0x437014 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x437033; continue; }
  pc = 0x437017; continue;
 }
 0x437017 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x437065; continue; }
  pc = 0x43701a; continue;
 }
 0x43701a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5049b0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x504984u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x44u32.wrapping_add(cpu.edx)); cpu.push(0x437031); cpu.call(t);
  pc = 0x437069; continue;
 }
 0x437033 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5049acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x504984u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x40u32.wrapping_add(cpu.edx)); cpu.push(0x43704a); cpu.call(t);
  pc = 0x437069; continue;
 }
 0x43704c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5049a8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x504984u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.push(0x437063); cpu.call(t);
  pc = 0x437069; continue;
 }
 0x437065 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x437069; continue;
 }
 0x437069 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x437090; continue; }
  pc = 0x43706d; continue;
 }
 0x43706d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x504818u32; cpu.push(v); }
  cpu.push(0x437078); f_00437180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x504818u32; cpu.push(v); }
  { let v = 0x4c3c10u32; cpu.push(v); }
  cpu.push(0x43708a); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x437090 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x437096 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004370a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4370a0); }
 let mut pc: u32 = 0x4370a0;
 loop { match pc {
 0x4370a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4370c6; continue; }
  pc = 0x4370a8; continue;
 }
 0x4370a8 => {
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4370c6; continue; }
  pc = 0x4370ad; continue;
 }
 0x4370ad => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50491cu32.wrapping_add(cpu.eax.wrapping_mul(8))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4370c6; continue; }
  pc = 0x4370be; continue;
 }
 0x4370be => {
  { let v: u32 = cpu.r32(0x5049a4u32.wrapping_add(cpu.eax.wrapping_mul(8))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4370c6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004370d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4370d0); }
 let mut pc: u32 = 0x4370d0;
 loop { match pc {
 0x4370d0 => {
  { let v: u32 = cpu.r32(0x505594u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4370e2; continue; }
  pc = 0x4370db; continue;
 }
 0x4370db => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4370e2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x437157; continue; }
  pc = 0x4370ea; continue;
 }
 0x4370ea => {
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x437157; continue; }
  pc = 0x4370ef; continue;
 }
 0x4370ef => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x50491cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x437157; continue; }
  pc = 0x437102; continue;
 }
 0x437102 => {
  { let v: u32 = cpu.r32(0x50499cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43710e); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x437130; continue; }
  pc = 0x437115; continue;
 }
 0x437115 => {
  { let v = 0x4c3c9cu32; cpu.push(v); }
  { let v = 0x2a0u32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x437129); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x437130 => {
  { let v: u32 = cpu.r32(0x504984u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(0x43713c); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x50491cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x504984u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x437157 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00437160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x437160); }
 let mut pc: u32 = 0x437160;
 loop { match pc {
 0x437160 => {
  { let v: u32 = 0x50491cu32; cpu.eax = v; }
  pc = 0x437165; continue;
 }
 0x437165 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x98u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x5054fcu32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x437165; continue; }
  pc = 0x437177; continue;
 }
 0x437177 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00437180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x437180); }
 let mut pc: u32 = 0x437180;
 loop { match pc {
 0x437180 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x8007000eu32); }
  { let v = cpu.edi; cpu.push(v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4371a7; continue; }
  pc = 0x43718d; continue;
 }
 0x43718d => {
  if cpu.zf { pc = 0x4371a0; continue; }
  pc = 0x43718f; continue;
 }
 0x43718f => {
  { cpu.sub32(cpu.eax, 0x80040110u32); }
  if !cpu.zf { pc = 0x4371d0; continue; }
  pc = 0x437196; continue;
 }
 0x437196 => {
  { let v: u32 = 0x4c3d44u32; cpu.edi = v; }
  pc = 0x43722a; continue;
 }
 0x4371a0 => {
  { let v: u32 = 0x4c3d30u32; cpu.edi = v; }
  pc = 0x4371fe; continue;
 }
 0x4371a7 => {
  { cpu.sub32(cpu.eax, 0x8878000au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4371c5; continue; }
  pc = 0x4371ae; continue;
 }
 0x4371ae => {
  if cpu.zf { pc = 0x4371be; continue; }
  pc = 0x4371b0; continue;
 }
 0x4371b0 => {
  { cpu.sub32(cpu.eax, 0x80070057u32); }
  if !cpu.zf { pc = 0x4371d0; continue; }
  pc = 0x4371b7; continue;
 }
 0x4371b7 => {
  { let v: u32 = 0x4c3d1cu32; cpu.edi = v; }
  pc = 0x43722a; continue;
 }
 0x4371be => {
  { let v: u32 = 0x4c3d0cu32; cpu.edi = v; }
  pc = 0x4371fe; continue;
 }
 0x4371c5 => {
  { cpu.sub32(cpu.eax, 0x88780078u32); }
  if cpu.zf { pc = 0x437225; continue; }
  pc = 0x4371cc; continue;
 }
 0x4371cc => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4371f9; continue; }
  pc = 0x4371d0; continue;
 }
 0x4371d0 => {
  { let v: u32 = 0x4c363cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4371f9 => {
  { let v: u32 = 0x4c3d04u32; cpu.edi = v; }
  pc = 0x4371fe; continue;
 }
 0x4371fe => {
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x437225 => {
  { let v: u32 = 0x4c3cf4u32; cpu.edi = v; }
  pc = 0x43722a; continue;
 }
 0x43722a => {
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00437260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x437260); }
 let mut pc: u32 = 0x437260;
 loop { match pc {
 0x437260 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x437273; continue; }
  pc = 0x43726c; continue;
 }
 0x43726c => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x437273; continue;
 }
 0x437273 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x437281; continue; }
  pc = 0x43727b; continue;
 }
 0x43727b => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x437281; continue;
 }
 0x437281 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x43728f; continue; }
  pc = 0x437289; continue;
 }
 0x437289 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x43728f; continue;
 }
 0x43728f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x46464952u32); }
  if !cpu.zf { pc = 0x437349; continue; }
  pc = 0x4372ad; continue;
 }
 0x4372ad => {
  { cpu.sub32(cpu.esi, 0x45564157u32); }
  if !cpu.zf { pc = 0x437349; continue; }
  pc = 0x4372b9; continue;
 }
 0x4372b9 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x437349; continue; }
  pc = 0x4372c5; continue;
 }
 0x4372c5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x20746d66u32); }
  if cpu.zf { pc = 0x43730a; continue; }
  pc = 0x4372d8; continue;
 }
 0x4372d8 => {
  { cpu.sub32(cpu.ecx, 0x61746164u32); }
  if !cpu.zf { pc = 0x43732e; continue; }
  pc = 0x4372e0; continue;
 }
 0x4372e0 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4372e9; continue; }
  pc = 0x4372e4; continue;
 }
 0x4372e4 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x4372f2; continue; }
  pc = 0x4372e9; continue;
 }
 0x4372e9 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x43732e; continue; }
  pc = 0x4372ed; continue;
 }
 0x4372ed => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x43732e; continue; }
  pc = 0x4372f2; continue;
 }
 0x4372f2 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4372f8; continue; }
  pc = 0x4372f6; continue;
 }
 0x4372f6 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4372f8; continue;
 }
 0x4372f8 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4372fe; continue; }
  pc = 0x4372fc; continue;
 }
 0x4372fc => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4372fe; continue;
 }
 0x4372fe => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x43733f; continue; }
  pc = 0x437302; continue;
 }
 0x437302 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x43733f; continue; }
  pc = 0x437308; continue;
 }
 0x437308 => {
  pc = 0x43732e; continue;
 }
 0x43730a => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x43732e; continue; }
  pc = 0x43730e; continue;
 }
 0x43730e => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x43732e; continue; }
  pc = 0x437314; continue;
 }
 0x437314 => {
  { cpu.sub32(cpu.edx, 0xeu32); }
  if cpu.cf { pc = 0x437349; continue; }
  pc = 0x437319; continue;
 }
 0x437319 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x437325; continue; }
  pc = 0x437320; continue;
 }
 0x437320 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x43732e; continue; }
  pc = 0x437325; continue;
 }
 0x437325 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x43733f; continue; }
  pc = 0x437329; continue;
 }
 0x437329 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x43733f; continue; }
  pc = 0x43732e; continue;
 }
 0x43732e => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xfffffffeu32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { cpu.poll(); pc = 0x4372c5; continue; }
  pc = 0x437338; continue;
 }
 0x437338 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43733f => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x437349 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00437350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x437350); }
 let mut pc: u32 = 0x437350;
 loop { match pc {
 0x437350 => {
  { let v: u32 = cpu.r32(0x505594u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x43736e; continue; }
  pc = 0x437361; continue;
 }
 0x437361 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43736e => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x437470; continue; }
  pc = 0x43737a; continue;
 }
 0x43737a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x437470; continue; }
  pc = 0x437386; continue;
 }
 0x437386 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x437470; continue; }
  pc = 0x437392; continue;
 }
 0x437392 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4373b3); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x88780096u32); }
  if !cpu.zf { pc = 0x4373da; continue; }
  pc = 0x4373ba; continue;
 }
 0x4373ba => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x50u32.wrapping_add(cpu.ebp)); cpu.push(0x4373be); cpu.call(t);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4373da); cpu.call(t);
  pc = 0x4373da; continue;
 }
 0x4373da => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x437439; continue; }
  pc = 0x4373de; continue;
 }
 0x4373de => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x437421; continue; }
  pc = 0x437400; continue;
 }
 0x437400 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  pc = 0x437421; continue;
 }
 0x437421 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4cu32.wrapping_add(cpu.ebp)); cpu.push(0x437435); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x437463; continue; }
  pc = 0x437439; continue;
 }
 0x437439 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x504818u32; cpu.push(v); }
  cpu.push(0x437444); f_00437180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x504818u32; cpu.push(v); }
  { let v = 0x4c3c10u32; cpu.push(v); }
  cpu.push(0x437456); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x437463 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x437470 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00437480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x437480); }
 let mut pc: u32 = 0x437480;
 loop { match pc {
 0x437480 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xfffff830u32); }
  if (cpu.sf == cpu.of) { pc = 0x437494; continue; }
  pc = 0x43748d; continue;
 }
 0x43748d => {
  { let v: u32 = 0xffffd8f0u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x437494 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4374d4; continue; }
  pc = 0x43749c; continue;
 }
 0x43749c => {
  { cpu.sub32(cpu.eax, 0x78u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4374d4; continue; }
  pc = 0x4374a1; continue;
 }
 0x4374a1 => {
  { let v: u32 = cpu.r32(0x504638u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x51eb851fu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.imul32(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 5u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0xfffff830u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4374f3; continue; }
  pc = 0x4374d0; continue;
 }
 0x4374d0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4374d4 => {
  { let v = 0x4c3c9cu32; cpu.push(v); }
  { let v = 0x46du32; cpu.push(v); }
  { let v = 0x4c3c24u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x4374ed); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4374f3; continue;
 }
 0x4374f3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00437500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x437500); }
 let mut pc: u32 = 0x437500;
 loop { match pc {
 0x437500 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43751e; continue; }
  pc = 0x437508; continue;
 }
 0x437508 => {
  { cpu.sub32(cpu.eax, 0x78u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43751e; continue; }
  pc = 0x43750d; continue;
 }
 0x43750d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x504638u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43751e => {
  { let v = 0x4c3c9cu32; cpu.push(v); }
  { let v = 0x493u32; cpu.push(v); }
  { let v = 0x4c3c24u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x437537); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00437540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x437540); }
 let mut pc: u32 = 0x437540;
 loop { match pc {
 0x437540 => {
  { let v: u32 = cpu.r32(0x505594u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00437550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x437550); }
 let mut pc: u32 = 0x437550;
 loop { match pc {
 0x437550 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x505594u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00437560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x437560); }
 let mut pc: u32 = 0x437560;
 loop { match pc {
 0x437560 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x694u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xfu32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4375b3; continue; }
  pc = 0x437573; continue;
 }
 0x437573 => {
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x437579; continue;
 }
 0x437579 => {
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x525830u32); cpu.push(0x43758c); cpu.call(t);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x525834u32); cpu.push(0x43759a); cpu.call(t);
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x525500u32); cpu.push(0x4375a1); cpu.call(t);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x4375b3 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x110u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4384dc; continue; }
  pc = 0x4375be; continue;
 }
 0x4375be => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x4375c5; continue;
 }
 0x4375c5 => {
  { let v: u32 = cpu.r32(0x6b0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0xfffffaddu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xa2u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4384ec; continue; }
  pc = 0x4375dd; continue;
 }
 0x4375dd => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x438530u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4384fcu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x4375ec => {
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x525824u32); cpu.push(0x4375fc); cpu.call(t);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x43760b => {
  { let v: u32 = 0x4fa524u32; cpu.esi = v; }
  cpu.push(0x437615); f_00419a30(cpu);
  pc = 0x437615; continue;
 }
 0x437615 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43763d; continue; }
  pc = 0x43761f; continue;
 }
 0x43761f => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x437639; continue; }
  pc = 0x437623; continue;
 }
 0x437623 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43763d; continue; }
  pc = 0x43762f; continue;
 }
 0x43762f => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x437615; continue; }
  pc = 0x437639; continue;
 }
 0x437639 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x437642; continue;
 }
 0x43763d => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x437642; continue;
 }
 0x437642 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43766a; continue; }
  pc = 0x437646; continue;
 }
 0x437646 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c0094u32; cpu.push(v); }
  { let v = 0x4c401cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x525850u32); cpu.push(0x437658); cpu.call(t);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x43766a => {
  cpu.push(0x43766f); f_00419a30(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x437675); f_00453df0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x43767d); f_00463150(cpu);
  { let v: u32 = cpu.r32(0x52584cu32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1a8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4c4000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x437696); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4376a6); f_00438980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43770e; continue; }
  pc = 0x4376ad; continue;
 }
 0x4376ad => {
  { let v: u32 = cpu.r32(0x525850u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c3ff8u32; cpu.push(v); }
  { let v = 0x4c3fccu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4376c1); cpu.call(t);
  cpu.push(0x4376c6); f_00453df0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x4376ce); f_00463150(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x98u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c3facu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4376e1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4376f9); f_00438bb0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43770e; continue; }
  pc = 0x437700; continue;
 }
 0x437700 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c0094u32; cpu.push(v); }
  { let v = 0x4c3f8cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43770e); cpu.call(t);
  pc = 0x43770e; continue;
 }
 0x43770e => {
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4c3f7cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x437725); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x437737); f_0047f110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x437749 => {
  cpu.push(0x43774e); f_00453df0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1a0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x4c3f64u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x5256c0u32); cpu.push(0x437762); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x437774); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c3f7cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x43778b); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43779d); f_0047f110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x4377af => {
  cpu.push(0x4377b4); f_00419ad0(cpu);
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x551u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x52581cu32); cpu.push(0x4377cc); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x525820u32); cpu.push(0x4377d3); cpu.call(t);
  cpu.push(0x4377d8); f_00419ae0(cpu);
  { let v: u32 = cpu.r32(0x52584cu32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1a0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4c3f5cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4377ee); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  cpu.push(0x4377f6); f_00419ae0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4377fc); f_00419ad0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x437802); f_00402cb0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43782f; continue; }
  pc = 0x437809; continue;
 }
 0x437809 => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x10cu32; cpu.push(v); }
  { let v = 0x4c3f18u32; cpu.push(v); }
  cpu.push(0x43781d); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x43782f => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4c3f00u32; cpu.push(v); }
  { let v = 0x4c3eecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x525850u32); cpu.push(0x437842); cpu.call(t);
  cpu.push(0x437847); f_00419ae0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43784d); f_00419ad0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1a4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4c058cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43785d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x43786f); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x437878); f_00407640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x437883; continue;
 }
 0x437883 => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x11au32; cpu.push(v); }
  { let v = 0x4c0580u32; cpu.push(v); }
  cpu.push(0x437897); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x4378a9 => {
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = 0x4cu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3ed0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3ec4u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1808u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x437966); f_00482620(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x43796e; continue;
 }
 0x43796e => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  cpu.push(0x43798b); f_00419ae0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x5fu32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x525640u32); cpu.push(0x4379b7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4379c3); f_00419ad0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x52561cu32); cpu.push(0x4379ca); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x4384e4; continue;
 }
 0x4379d3 => {
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = 0x4cu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x100u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3ea4u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3e98u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1808u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x437a90); f_00482620(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x437a98; continue;
 }
 0x437a98 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  cpu.push(0x437ab5); f_0043b150(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  cpu.push(0x437add); f_0043b6a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x437ae9); f_0043b6a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x437af5); f_0043b6a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x437b01); f_0043b6a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x437b0b); f_0043b1d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x437b13); f_00417d30(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x437b2e; continue; }
  pc = 0x437b17; continue;
 }
 0x437b17 => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x19cu32; cpu.push(v); }
  { let v = 0x4c171cu32; cpu.push(v); }
  cpu.push(0x437b2b); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x437b2e; continue;
 }
 0x437b2e => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x437b35); f_00417bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x437b53; continue; }
  pc = 0x437b3c; continue;
 }
 0x437b3c => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x19du32; cpu.push(v); }
  { let v = 0x4c16fcu32; cpu.push(v); }
  cpu.push(0x437b50); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x437b53; continue;
 }
 0x437b53 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x437b59); f_004385e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4c3f00u32; cpu.push(v); }
  { let v = 0x4c3e8cu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x525850u32); cpu.push(0x437b6f); cpu.call(t);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x437b7e => {
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = 0x34u32; cpu.push(v); }
  { let v = 0x4c3e74u32; cpu.push(v); }
  { let v = 0x4c3e18u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x525850u32); cpu.push(0x437b98); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x7u32); }
  if cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x437ba1; continue;
 }
 0x437ba1 => {
  { let v: u32 = cpu.r32(0x52581cu32); cpu.ebx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x53du32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x437bb8); cpu.call(t);
  { let v: u32 = cpu.r32(0x525820u32); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x437bc1); cpu.call(t);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x5256c4u32); cpu.push(0x437bcc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x53eu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x437be2); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x437be5); cpu.call(t);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x5256c4u32); cpu.push(0x437bf0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, 0xau32); }
  if (cpu.sf != cpu.of) { pc = 0x437c8d; continue; }
  pc = 0x437bfc; continue;
 }
 0x437bfc => {
  { cpu.sub32(cpu.esi, 0x32u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x437c8d; continue; }
  pc = 0x437c05; continue;
 }
 0x437c05 => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if (cpu.sf != cpu.of) { pc = 0x437c6c; continue; }
  pc = 0x437c0a; continue;
 }
 0x437c0a => {
  { cpu.sub32(cpu.eax, 0x32u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x437c6c; continue; }
  pc = 0x437c0f; continue;
 }
 0x437c0f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x437c16); f_00419a70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.push(0x437c1e); f_0042ebf0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x437c39; continue; }
  pc = 0x437c22; continue;
 }
 0x437c22 => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x1e5u32; cpu.push(v); }
  { let v = 0x4c186cu32; cpu.push(v); }
  cpu.push(0x437c36); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x437c39; continue;
 }
 0x437c39 => {
  cpu.push(0x437c3e); f_0042eb70(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x437c46; continue;
 }
 0x437c46 => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x1e6u32; cpu.push(v); }
  { let v = 0x4c1958u32; cpu.push(v); }
  cpu.push(0x437c5a); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x437c6c => {
  { let v = 0x4c3e00u32; cpu.push(v); }
  { let v = 0x4c0094u32; cpu.push(v); }
  cpu.push(0x437c7b); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x437c8d => {
  { let v = 0x4c3de8u32; cpu.push(v); }
  { let v = 0x4c0094u32; cpu.push(v); }
  cpu.push(0x437c9c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x437cae => {
  { let v: u32 = cpu.r32(0x523038u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x523034u32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x444c60u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x87u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x525838u32); cpu.push(0x437ccd); cpu.call(t);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x437cdc => {
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4cu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = 0x4c3dc8u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x100u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3e98u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1808u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x437d99); f_00482620(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x437da1; continue;
 }
 0x437da1 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x437db0); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x437dbd); f_00407c20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x437dca); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x437dd3); f_004385e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4c3f00u32; cpu.push(v); }
  { let v = 0x4c3db8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x525850u32); cpu.push(0x437de9); cpu.call(t);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x437df8 => {
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x4c3db0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4cu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = 0x4c3dc8u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x105u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3e98u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1808u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3db0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x437eb2); f_00482626(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x437eba; continue;
 }
 0x437eba => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x4u32); cpu.edx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x437f0f); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x437f1c); f_00407bd0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x437f29); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x437f3b => {
  cpu.push(0x437f40); f_00431310(cpu);
  cpu.push(0x437f45); f_00419ad0(cpu);
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x52581cu32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x551u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x437f5f); cpu.call(t);
  { let v: u32 = cpu.r32(0x525820u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x437f68); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x590u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x437f7c); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x437f7f); cpu.call(t);
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x437f8c); f_00419a90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x437f94); f_00419b10(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x64u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x54du32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x437fa1); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x437fa4); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x568u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x437fb8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x437fbb); cpu.call(t);
  { let v: u32 = cpu.r32(0x5256c4u32); cpu.ebp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x437fcb); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x437fd6); f_00419af0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x56du32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x437fed); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x437ff0); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x437ffa); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x438005); f_00419af0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x56fu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43801c); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43801f); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438029); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x438034); f_00419af0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x570u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43804b); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43804e); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438058); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x438063); f_00419af0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x58cu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43807a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43807d); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438087); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438090); f_00419b60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x58du32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4380a7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4380aa); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4380b4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4380bd); f_00419b40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x5bcu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4380d4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4380d7); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4380e1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4380ea); f_00419b20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x5bdu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438101); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438104); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x43810e); cpu.call(t);
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 6u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438120); f_00419b80(cpu);
  { let v: u32 = cpu.r32(0x525810u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x575u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438131); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43813f; continue; }
  pc = 0x438136; continue;
 }
 0x438136 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43813c); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43813f; continue;
 }
 0x43813f => {
  { let v = 0x576u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438147); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x438156; continue; }
  pc = 0x43814c; continue;
 }
 0x43814c => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x438153); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438156; continue;
 }
 0x438156 => {
  { let v = 0x577u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43815e); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43816d; continue; }
  pc = 0x438163; continue;
 }
 0x438163 => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x43816a); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43816d; continue;
 }
 0x43816d => {
  { let v = 0x564u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438175); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x438184; continue; }
  pc = 0x43817a; continue;
 }
 0x43817a => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x438181); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438184; continue;
 }
 0x438184 => {
  { let v = 0x565u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43818c); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43819b; continue; }
  pc = 0x438191; continue;
 }
 0x438191 => {
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x438198); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43819b; continue;
 }
 0x43819b => {
  { cpu.sub32(cpu.r32(0x6b0u32.wrapping_add(cpu.esp)), 0x525u32); }
  if !cpu.zf { pc = 0x438341; continue; }
  pc = 0x4381ac; continue;
 }
 0x4381ac => {
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x4c3da8u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4cu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4c3ea4u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x105u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x2a8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3e98u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1808u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3da8u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43825f); f_00482626(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x438267; continue;
 }
 0x438267 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x4u32); cpu.edx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  cpu.push(0x4382b9); f_00419a30(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4382e2); f_00438970(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4382f4); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438301); f_00419820(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43830e); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  cpu.push(0x43831d); f_0043b150(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x438440; continue;
 }
 0x438341 => {
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  cpu.push(0x43836f); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x438377); f_004632b0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4c3da0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(1, true); }
  cpu.push(0x4383e4); f_00438970(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438411; continue; }
  pc = 0x4383eb; continue;
 }
 0x4383eb => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x301u32; cpu.push(v); }
  { let v = 0x4c3d94u32; cpu.push(v); }
  cpu.push(0x4383ff); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x438411 => {
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438423); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438430); f_00419820(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43843d); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438440; continue;
 }
 0x438440 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x438446); f_004385e0(cpu);
  { let v: u32 = cpu.r32(0x525850u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4c3f00u32; cpu.push(v); }
  { let v = 0x4c3d80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43845e); cpu.call(t);
  cpu.push(0x438463); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x43846b); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c18e0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x438482); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438492); f_00438980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x438499; continue;
 }
 0x438499 => {
  { let v = 0x34u32; cpu.push(v); }
  { let v = 0x4c3e74u32; cpu.push(v); }
  { let v = 0x4c3d58u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4384a8); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x6u32); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x4384ad; continue;
 }
 0x4384ad => {
  { let v: u32 = cpu.r32(0x523038u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x523034u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x444c60u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x87u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x525838u32); cpu.push(0x4384cd); cpu.call(t);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x4384dc => {
  { let v: u32 = cpu.r32(0x6a8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x4384e4; continue;
 }
 0x4384e4 => {
  cpu.push(0x4384e9); f_004385e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4384ec; continue;
 }
 0x4384ec => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438020); }
 let mut pc: u32 = 0x438020;
 loop { match pc {
 0x438020 => {
  { let a = cpu.esp; let b = cpu.eax; { let v: u32 = b; cpu.esp = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u8 = (cpu.eax as u8) & 0x94u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx), v); }
  cpu.unimplemented(0x438028, "Aad");
  cpu.unimplemented(0x43802a, "Les");
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x438034); f_00419af0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x570u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43804b); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43804e); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438058); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x438063); f_00419af0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x58cu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43807a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43807d); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438087); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438090); f_00419b60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x58du32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4380a7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4380aa); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4380b4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4380bd); f_00419b40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x5bcu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4380d4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4380d7); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4380e1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4380ea); f_00419b20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x5bdu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438101); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438104); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x43810e); cpu.call(t);
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 6u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438120); f_00419b80(cpu);
  { let v: u32 = cpu.r32(0x525810u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x575u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438131); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43813f; continue; }
  pc = 0x438136; continue;
 }
 0x438136 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43813c); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43813f; continue;
 }
 0x43813f => {
  { let v = 0x576u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438147); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x438156; continue; }
  pc = 0x43814c; continue;
 }
 0x43814c => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x438153); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438156; continue;
 }
 0x438156 => {
  { let v = 0x577u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43815e); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43816d; continue; }
  pc = 0x438163; continue;
 }
 0x438163 => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x43816a); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43816d; continue;
 }
 0x43816d => {
  { let v = 0x564u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438175); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x438184; continue; }
  pc = 0x43817a; continue;
 }
 0x43817a => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x438181); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438184; continue;
 }
 0x438184 => {
  { let v = 0x565u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43818c); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43819b; continue; }
  pc = 0x438191; continue;
 }
 0x438191 => {
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x438198); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43819b; continue;
 }
 0x43819b => {
  { cpu.sub32(cpu.r32(0x6b0u32.wrapping_add(cpu.esp)), 0x525u32); }
  if !cpu.zf { pc = 0x438341; continue; }
  pc = 0x4381ac; continue;
 }
 0x4381ac => {
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x4c3da8u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4cu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4c3ea4u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x105u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x2a8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3e98u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1808u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3da8u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43825f); f_00482626(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x438267; continue;
 }
 0x438267 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x4u32); cpu.edx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  cpu.push(0x4382b9); f_00419a30(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4382e2); f_00438970(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4382f4); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438301); f_00419820(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43830e); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  cpu.push(0x43831d); f_0043b150(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x438440; continue;
 }
 0x438341 => {
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  cpu.push(0x43836f); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x438377); f_004632b0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4c3da0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(1, true); }
  cpu.push(0x4383e4); f_00438970(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438411; continue; }
  pc = 0x4383eb; continue;
 }
 0x4383eb => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x301u32; cpu.push(v); }
  { let v = 0x4c3d94u32; cpu.push(v); }
  cpu.push(0x4383ff); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x438411 => {
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438423); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438430); f_00419820(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43843d); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438440; continue;
 }
 0x438440 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x438446); f_004385e0(cpu);
  { let v: u32 = cpu.r32(0x525850u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4c3f00u32; cpu.push(v); }
  { let v = 0x4c3d80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43845e); cpu.call(t);
  cpu.push(0x438463); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x43846b); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c18e0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x438482); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438492); f_00438980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x438499; continue;
 }
 0x438499 => {
  { let v = 0x34u32; cpu.push(v); }
  { let v = 0x4c3e74u32; cpu.push(v); }
  { let v = 0x4c3d58u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4384a8); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x6u32); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x4384ad; continue;
 }
 0x4384ad => {
  { let v: u32 = cpu.r32(0x523038u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x523034u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x444c60u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x87u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x525838u32); cpu.push(0x4384cd); cpu.call(t);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x4384ec => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438024(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438024); }
 let mut pc: u32 = 0x438024;
 loop { match pc {
 0x438024 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438029); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x438034); f_00419af0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x570u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43804b); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43804e); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438058); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x438063); f_00419af0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x58cu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43807a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43807d); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438087); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438090); f_00419b60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x58du32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4380a7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4380aa); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4380b4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4380bd); f_00419b40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x5bcu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4380d4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4380d7); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4380e1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4380ea); f_00419b20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x5bdu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438101); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438104); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x43810e); cpu.call(t);
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 6u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438120); f_00419b80(cpu);
  { let v: u32 = cpu.r32(0x525810u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x575u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438131); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43813f; continue; }
  pc = 0x438136; continue;
 }
 0x438136 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43813c); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43813f; continue;
 }
 0x43813f => {
  { let v = 0x576u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438147); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x438156; continue; }
  pc = 0x43814c; continue;
 }
 0x43814c => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x438153); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438156; continue;
 }
 0x438156 => {
  { let v = 0x577u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43815e); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43816d; continue; }
  pc = 0x438163; continue;
 }
 0x438163 => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x43816a); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43816d; continue;
 }
 0x43816d => {
  { let v = 0x564u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438175); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x438184; continue; }
  pc = 0x43817a; continue;
 }
 0x43817a => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x438181); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438184; continue;
 }
 0x438184 => {
  { let v = 0x565u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43818c); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43819b; continue; }
  pc = 0x438191; continue;
 }
 0x438191 => {
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x438198); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43819b; continue;
 }
 0x43819b => {
  { cpu.sub32(cpu.r32(0x6b0u32.wrapping_add(cpu.esp)), 0x525u32); }
  if !cpu.zf { pc = 0x438341; continue; }
  pc = 0x4381ac; continue;
 }
 0x4381ac => {
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x4c3da8u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4cu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4c3ea4u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x105u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x2a8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3e98u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1808u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3da8u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43825f); f_00482626(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x438267; continue;
 }
 0x438267 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x4u32); cpu.edx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  cpu.push(0x4382b9); f_00419a30(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4382e2); f_00438970(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4382f4); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438301); f_00419820(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43830e); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  cpu.push(0x43831d); f_0043b150(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x438440; continue;
 }
 0x438341 => {
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  cpu.push(0x43836f); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x438377); f_004632b0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4c3da0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(1, true); }
  cpu.push(0x4383e4); f_00438970(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438411; continue; }
  pc = 0x4383eb; continue;
 }
 0x4383eb => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x301u32; cpu.push(v); }
  { let v = 0x4c3d94u32; cpu.push(v); }
  cpu.push(0x4383ff); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x438411 => {
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438423); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438430); f_00419820(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43843d); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438440; continue;
 }
 0x438440 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x438446); f_004385e0(cpu);
  { let v: u32 = cpu.r32(0x525850u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4c3f00u32; cpu.push(v); }
  { let v = 0x4c3d80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43845e); cpu.call(t);
  cpu.push(0x438463); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x43846b); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c18e0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x438482); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438492); f_00438980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x438499; continue;
 }
 0x438499 => {
  { let v = 0x34u32; cpu.push(v); }
  { let v = 0x4c3e74u32; cpu.push(v); }
  { let v = 0x4c3d58u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4384a8); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x6u32); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x4384ad; continue;
 }
 0x4384ad => {
  { let v: u32 = cpu.r32(0x523038u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x523034u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x444c60u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x87u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x525838u32); cpu.push(0x4384cd); cpu.call(t);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x4384ec => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438044(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438044); }
 let mut pc: u32 = 0x438044;
 loop { match pc {
 0x438044 => {
  if cpu.of { pc = 0x43804b; continue; }
  pc = 0x438046; continue;
 }
 0x438046 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43804b); cpu.call(t);
  pc = 0x43804b; continue;
 }
 0x43804b => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43804e); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438058); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x438063); f_00419af0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x58cu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43807a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43807d); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438087); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438090); f_00419b60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x58du32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4380a7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4380aa); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4380b4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4380bd); f_00419b40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x5bcu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4380d4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4380d7); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4380e1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4380ea); f_00419b20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v = 0x5bdu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438101); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438104); cpu.call(t);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x43810e); cpu.call(t);
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 6u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438120); f_00419b80(cpu);
  { let v: u32 = cpu.r32(0x525810u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x575u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438131); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43813f; continue; }
  pc = 0x438136; continue;
 }
 0x438136 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43813c); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43813f; continue;
 }
 0x43813f => {
  { let v = 0x576u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438147); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x438156; continue; }
  pc = 0x43814c; continue;
 }
 0x43814c => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x438153); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438156; continue;
 }
 0x438156 => {
  { let v = 0x577u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43815e); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43816d; continue; }
  pc = 0x438163; continue;
 }
 0x438163 => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x43816a); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43816d; continue;
 }
 0x43816d => {
  { let v = 0x564u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x438175); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x438184; continue; }
  pc = 0x43817a; continue;
 }
 0x43817a => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x438181); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438184; continue;
 }
 0x438184 => {
  { let v = 0x565u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43818c); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43819b; continue; }
  pc = 0x438191; continue;
 }
 0x438191 => {
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x438198); f_00419ab0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43819b; continue;
 }
 0x43819b => {
  { cpu.sub32(cpu.r32(0x6b0u32.wrapping_add(cpu.esp)), 0x525u32); }
  if !cpu.zf { pc = 0x438341; continue; }
  pc = 0x4381ac; continue;
 }
 0x4381ac => {
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x4c3da8u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4cu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x4c3ea4u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x105u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x2a8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3e98u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1808u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c3da8u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43825f); f_00482626(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x438267; continue;
 }
 0x438267 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x4u32); cpu.edx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  cpu.push(0x4382b9); f_00419a30(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4382e2); f_00438970(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4382f4); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438301); f_00419820(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43830e); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  cpu.push(0x43831d); f_0043b150(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x438440; continue;
 }
 0x438341 => {
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  cpu.push(0x43836f); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x438377); f_004632b0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4c3da0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(1, true); }
  cpu.push(0x4383e4); f_00438970(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438411; continue; }
  pc = 0x4383eb; continue;
 }
 0x4383eb => {
  { let v = 0x4c3f28u32; cpu.push(v); }
  { let v = 0x301u32; cpu.push(v); }
  { let v = 0x4c3d94u32; cpu.push(v); }
  cpu.push(0x4383ff); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x438411 => {
  { let v: u32 = 0x2a4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438423); f_004389b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438430); f_00419820(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43843d); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x438440; continue;
 }
 0x438440 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x438446); f_004385e0(cpu);
  { let v: u32 = cpu.r32(0x525850u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4c3f00u32; cpu.push(v); }
  { let v = 0x4c3d80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x43845e); cpu.call(t);
  cpu.push(0x438463); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x43846b); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c18e0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x438482); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x4a4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438492); f_00438980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x438499; continue;
 }
 0x438499 => {
  { let v = 0x34u32; cpu.push(v); }
  { let v = 0x4c3e74u32; cpu.push(v); }
  { let v = 0x4c3d58u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4384a8); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x6u32); }
  if !cpu.zf { pc = 0x4384ec; continue; }
  pc = 0x4384ad; continue;
 }
 0x4384ad => {
  { let v: u32 = cpu.r32(0x523038u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x523034u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x444c60u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x87u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x525838u32); cpu.push(0x4384cd); cpu.call(t);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x4384ec => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x694u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004385e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4385e0); }
 let mut pc: u32 = 0x4385e0;
 loop { match pc {
 0x4385e0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x80u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x4fa524u32; cpu.esi = v; }
  cpu.push(0x4385f4); f_0043b150(cpu);
  pc = 0x4385f4; continue;
 }
 0x4385f4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43861c; continue; }
  pc = 0x4385fe; continue;
 }
 0x4385fe => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x438618; continue; }
  pc = 0x438602; continue;
 }
 0x438602 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43861c; continue; }
  pc = 0x43860e; continue;
 }
 0x43860e => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x4385f4; continue; }
  pc = 0x438618; continue;
 }
 0x438618 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x438621; continue;
 }
 0x43861c => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x438621; continue;
 }
 0x438621 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438628; continue; }
  pc = 0x438625; continue;
 }
 0x438625 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x43862a; continue;
 }
 0x438628 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x43862a; continue;
 }
 0x43862a => {
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x52581cu32); cpu.edi = v; }
  { let v = 0x55bu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43863f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x5257f8u32); cpu.push(0x438646); cpu.call(t);
  cpu.push(0x43864b); f_00419aa0(cpu);
  { let v: u32 = cpu.r32(0x52584cu32); cpu.ebp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4054u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438661); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x590u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438675); cpu.call(t);
  { let v: u32 = cpu.r32(0x525820u32); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x43867e); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x438685); f_00419b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438695); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x568u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4386a9); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4386ac); cpu.call(t);
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4386b3); f_00419b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4386c3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x56du32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4386d7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4386da); cpu.call(t);
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x4386e1); f_00419b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4386f1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x56fu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438705); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x438708); cpu.call(t);
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x43870f); f_00419b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x43871f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x570u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438733); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x438736); cpu.call(t);
  cpu.push(0x43873b); f_00419b50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438748); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x58du32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43875c); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x43875f); cpu.call(t);
  cpu.push(0x438764); f_00419b70(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438771); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x58cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438785); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x438788); cpu.call(t);
  cpu.push(0x43878d); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x522u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43879a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x43879d); cpu.call(t);
  cpu.push(0x4387a2); f_00419b10(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x54du32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4387af); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4387b2); cpu.call(t);
  cpu.push(0x4387b7); f_0043b150(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x542u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4387c4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4387c7); cpu.call(t);
  cpu.push(0x4387cc); f_00419a30(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x542u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4387d9); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4387dc); cpu.call(t);
  cpu.push(0x4387e1); f_00419ad0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x551u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4387ee); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4387f1); cpu.call(t);
  cpu.push(0x4387f6); f_00419b30(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x5256c0u32); cpu.push(0x438807); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x5bcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43881b); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x43881e); cpu.call(t);
  cpu.push(0x438823); f_00419ae0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x559u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438830); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x438833); cpu.call(t);
  cpu.push(0x438838); f_00419a50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x5256c0u32); cpu.push(0x438849); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x53du32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43885d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x438860); cpu.call(t);
  cpu.push(0x438865); f_00419a60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x5256c0u32); cpu.push(0x438876); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x53eu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x43888a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x43888d); cpu.call(t);
  cpu.push(0x438892); f_00419b90(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x51eb851fu32; cpu.eax = v; }
  { let v = cpu.ecx; cpu.imul32(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 9u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x4388b2); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x5bdu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4388c6); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4388c9); cpu.call(t);
  { let v: u32 = cpu.r32(0x5257fcu32); cpu.edi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x575u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4388d9); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x576u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4388e3); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x577u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4388ed); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x564u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4388f7); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x565u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438901); cpu.call(t);
  cpu.push(0x438906); f_00419ac0(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x438941; continue; }
  pc = 0x43890c; continue;
 }
 0x43890c => {
  cpu.poll(); pc = cpu.r32(0x438958u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x438913 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x575u32; cpu.push(v); }
  pc = 0x43893e; continue;
 }
 0x43891c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x576u32; cpu.push(v); }
  pc = 0x43893e; continue;
 }
 0x438925 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x577u32; cpu.push(v); }
  pc = 0x43893e; continue;
 }
 0x43892e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x564u32; cpu.push(v); }
  pc = 0x43893e; continue;
 }
 0x438937 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x565u32; cpu.push(v); }
  pc = 0x43893e; continue;
 }
 0x43893e => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x438941); cpu.call(t);
  pc = 0x438941; continue;
 }
 0x438941 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x438947); f_0047f040(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438970); }
 let mut pc: u32 = 0x438970;
 loop { match pc {
 0x438970 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x5255c0u32); cpu.push(0x43897b); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438980); }
 let mut pc: u32 = 0x438980;
 loop { match pc {
 0x438980 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43898f); f_004389e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4389a9; continue; }
  pc = 0x438996; continue;
 }
 0x438996 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4389a0); f_004041c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4389a9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004389b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4389b0); }
 let mut pc: u32 = 0x4389b0;
 loop { match pc {
 0x4389b0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xc0000000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x5255d4u32); cpu.push(0x4389cd); cpu.call(t);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u8 = (!cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn o_004389e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4389e0); }
 let mut pc: u32 = 0x4389e0;
 loop { match pc {
 0x4389e0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x108u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5255d4u32); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x80000000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x438a0c); cpu.call(t);
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x438a8d; continue;
 }
 0x438a8d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438aa0); }
 let mut pc: u32 = 0x438aa0;
 loop { match pc {
 0x438aa0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438aaf); f_00438b60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x438ac9; continue; }
  pc = 0x438ab6; continue;
 }
 0x438ab6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438ac0); f_004041c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438ac9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438ad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438ad0); }
 let mut pc: u32 = 0x438ad0;
 loop { match pc {
 0x438ad0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x108u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438ae0); f_00438eb0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x438b51; continue; }
  pc = 0x438ae7; continue;
 }
 0x438ae7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x110u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x80000000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(1, true); }
  let t = cpu.r32(0x5255d4u32); cpu.push(0x438b34); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x438b3c); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438b51 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438b60); }
 let mut pc: u32 = 0x438b60;
 loop { match pc {
 0x438b60 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x80000000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x5255d4u32); cpu.push(0x438b7d); cpu.call(t);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u8 = (!cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438b90); }
 let mut pc: u32 = 0x438b90;
 loop { match pc {
 0x438b90 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x5255bcu32); cpu.push(0x438b9d); cpu.call(t);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u8 = (!cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438bb0); }
 let mut pc: u32 = 0x438bb0;
 loop { match pc {
 0x438bb0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x5255b8u32); cpu.push(0x438bc2); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438bd0); }
 let mut pc: u32 = 0x438bd0;
 loop { match pc {
 0x438bd0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x5255d0u32); cpu.push(0x438bec); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438bf0); }
 let mut pc: u32 = 0x438bf0;
 loop { match pc {
 0x438bf0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x5255b4u32); cpu.push(0x438c0c); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438c10); }
 let mut pc: u32 = 0x438c10;
 loop { match pc {
 0x438c10 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438c22); f_004389e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438c46; continue; }
  pc = 0x438c29; continue;
 }
 0x438c29 => {
  { let v = 0x4c4084u32; cpu.push(v); }
  { let v = 0x223u32; cpu.push(v); }
  { let v = 0x4c0548u32; cpu.push(v); }
  cpu.push(0x438c3d); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438c46 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438c55); f_004389e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438c79; continue; }
  pc = 0x438c5c; continue;
 }
 0x438c5c => {
  { let v = 0x4c4084u32; cpu.push(v); }
  { let v = 0x228u32; cpu.push(v); }
  { let v = 0x4c0548u32; cpu.push(v); }
  cpu.push(0x438c70); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438c79 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438c88); f_00438b90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438c9a); f_00438b90(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4c4074u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438cb7); f_0044af30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438cdb; continue; }
  pc = 0x438cbe; continue;
 }
 0x438cbe => {
  { let v = 0x4c4084u32; cpu.push(v); }
  { let v = 0x23eu32; cpu.push(v); }
  { let v = 0x4bf090u32; cpu.push(v); }
  cpu.push(0x438cd2); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438cdb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438cfc); f_00438bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438d20; continue; }
  pc = 0x438d03; continue;
 }
 0x438d03 => {
  { let v = 0x4c4084u32; cpu.push(v); }
  { let v = 0x248u32; cpu.push(v); }
  { let v = 0x4c0510u32; cpu.push(v); }
  cpu.push(0x438d17); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438d20 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438d47); f_00438bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438d6b; continue; }
  pc = 0x438d4e; continue;
 }
 0x438d4e => {
  { let v = 0x4c4084u32; cpu.push(v); }
  { let v = 0x24du32; cpu.push(v); }
  { let v = 0x4c0510u32; cpu.push(v); }
  cpu.push(0x438d62); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438d6b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438d75); f_004041c0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438d82); f_004041c0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438d94); f_004389b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438db8; continue; }
  pc = 0x438d9b; continue;
 }
 0x438d9b => {
  { let v = 0x4c4084u32; cpu.push(v); }
  { let v = 0x260u32; cpu.push(v); }
  { let v = 0x4c26f0u32; cpu.push(v); }
  cpu.push(0x438daf); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438db8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax.wrapping_mul(2))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438ddf); f_00438bf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438e03; continue; }
  pc = 0x438de6; continue;
 }
 0x438de6 => {
  { let v = 0x4c4084u32; cpu.push(v); }
  { let v = 0x26au32; cpu.push(v); }
  { let v = 0x4c406cu32; cpu.push(v); }
  cpu.push(0x438dfa); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438e03 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x438e0d); f_0044b070(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x438e1a); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438e30); }
 let mut pc: u32 = 0x438e30;
 loop { match pc {
 0x438e30 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x438e73; continue; }
  pc = 0x438e41; continue;
 }
 0x438e41 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x438e9f; continue; }
  pc = 0x438e44; continue;
 }
 0x438e44 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0xfeu8); }
  if !cpu.zf { pc = 0x438e9f; continue; }
  pc = 0x438e4d; continue;
 }
 0x438e4d => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x438e6d; continue; }
  pc = 0x438e58; continue;
 }
 0x438e58 => {
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x438e5c; continue;
 }
 0x438e5c => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8) ^ (cpu.ecx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { cpu.poll(); pc = 0x438e5c; continue; }
  pc = 0x438e6d; continue;
 }
 0x438e6d => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438e73 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0xfeu8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x438e9f; continue; }
  pc = 0x438e8c; continue;
 }
 0x438e8c => {
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x438e90; continue;
 }
 0x438e90 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.edx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.cf { cpu.poll(); pc = 0x438e90; continue; }
  pc = 0x438e9f; continue;
 }
 0x438e9f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438eb0); }
 let mut pc: u32 = 0x438eb0;
 loop { match pc {
 0x438eb0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x200u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x5055a8u32; cpu.push(v); }
  { let v = 0x4c40a0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x438ecd); cpu.call(t);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x200u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438f10); }
 let mut pc: u32 = 0x438f10;
 loop { match pc {
 0x438f10 => {
  { let v: u8 = cpu.r8(0x5055a8u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438f20); }
 let mut pc: u32 = 0x438f20;
 loop { match pc {
 0x438f20 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x10cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4c40b8u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x52584cu32); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5255a8u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x438f48; continue;
 }
 0x438f48 => {
  { let v: u8 = (cpu.ebx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x41u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  let t = cpu.esi; cpu.push(0x438f58); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x438f83; continue; }
  pc = 0x438f5d; continue;
 }
 0x438f5d => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4c40b0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x438f6f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x438f7c); f_00438980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x438f96; continue; }
  pc = 0x438f83; continue;
 }
 0x438f83 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x19u32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x438f48; continue; }
  pc = 0x438f89; continue;
 }
 0x438f89 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x438f96 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x5055a8u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00438ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x438ff0); }
 let mut pc: u32 = 0x438ff0;
 loop { match pc {
 0x438ff0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x439052; continue; }
  pc = 0x438ff8; continue;
 }
 0x438ff8 => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x439052; continue; }
  pc = 0x438ffd; continue;
 }
 0x438ffd => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x505958u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x439032; continue; }
  pc = 0x439013; continue;
 }
 0x439013 => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0xdbu32; cpu.push(v); }
  { let v = 0x4c40e8u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43902c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439032 => {
  { let v: u32 = 0x0u32; cpu.w32(0x505958u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x50595cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x52563cu32); cpu.push(0x439049); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439052 => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0xd1u32; cpu.push(v); }
  { let v = 0x4c40d8u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43906b); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439080); }
 let mut pc: u32 = 0x439080;
 loop { match pc {
 0x439080 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0x505958u32; cpu.esi = v; }
  pc = 0x439089; continue;
 }
 0x439089 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x439097; continue; }
  pc = 0x43908e; continue;
 }
 0x43908e => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x439094); f_00438ff0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x439097; continue;
 }
 0x439097 => {
  { let v: u32 = cpu.esi.wrapping_add(0x494u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0x508720u32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x439089; continue; }
  pc = 0x4390a6; continue;
 }
 0x4390a6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004390b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4390b0); }
 let mut pc: u32 = 0x4390b0;
 loop { match pc {
 0x4390b0 => {
  { let v: u32 = 0x505958u32; cpu.eax = v; }
  pc = 0x4390b5; continue;
 }
 0x4390b5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x494u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x508720u32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x4390b5; continue; }
  pc = 0x4390c7; continue;
 }
 0x4390c7 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004390d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4390d0); }
 let mut pc: u32 = 0x4390d0;
 loop { match pc {
 0x4390d0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xa8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0xbcu32.wrapping_add(cpu.esp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x50580cu32; cpu.edi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xbu32); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x4391ce; continue; }
  pc = 0x4390ff; continue;
 }
 0x4390ff => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4392d0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4392bcu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x43910e => {
  { cpu.sub8(cpu.r8(0x50580du32), 0x5fu8); }
  if !cpu.zf { pc = 0x439138; continue; }
  pc = 0x439117; continue;
 }
 0x439117 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x50580eu32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439138 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x50580cu32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439159 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x439175; continue; }
  pc = 0x43915d; continue;
 }
 0x43915d => {
  { cpu.sub8(cpu.r8(0x50580bu32.wrapping_add(cpu.edx)), 0x5fu8); }
  if cpu.zf { pc = 0x4392ae; continue; }
  pc = 0x43916a; continue;
 }
 0x43916a => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x439175; continue; }
  pc = 0x43916e; continue;
 }
 0x43916e => {
  { let v: u8 = 0x0u8; cpu.w8(0x50580bu32.wrapping_add(cpu.edx), v); }
  pc = 0x439175; continue;
 }
 0x439175 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43918f => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43919a; continue; }
  pc = 0x439193; continue;
 }
 0x439193 => {
  { let v: u8 = 0x0u8; cpu.w8(0x50580cu32.wrapping_add(cpu.edx), v); }
  pc = 0x43919a; continue;
 }
 0x43919a => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4391b4 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4391ce => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.cf { pc = 0x4392ae; continue; }
  pc = 0x4391e1; continue;
 }
 0x4391e1 => {
  { cpu.sub8((cpu.ebx as u8), 0xffu8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4392ae; continue; }
  pc = 0x4391ea; continue;
 }
 0x4391ea => {
  { cpu.sub8((cpu.ebx as u8), 0x5fu8); }
  if cpu.zf { pc = 0x4392ae; continue; }
  pc = 0x4391f3; continue;
 }
 0x4391f3 => {
  { let v: u32 = cpu.r32(0x505950u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43920e; continue; }
  pc = 0x4391fc; continue;
 }
 0x4391fc => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if (cpu.sf != cpu.of) { pc = 0x4392ae; continue; }
  pc = 0x439205; continue;
 }
 0x439205 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4392ae; continue; }
  pc = 0x43920e; continue;
 }
 0x43920e => {
  { let v: u32 = 0x50580cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ebp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0xa1u32); }
  { cpu.movs(1, true); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4392ae; continue; }
  pc = 0x43923c; continue;
 }
 0x43923c => {
  { cpu.sub32(cpu.edx, cpu.r32(0x505804u32)); }
  if (cpu.sf == cpu.of) { pc = 0x4392ae; continue; }
  pc = 0x439244; continue;
 }
 0x439244 => {
  { let v: u32 = cpu.r32(0x505808u32); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x15u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43926a); f_00439c60(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x505800u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4392ae; continue; }
  pc = 0x43927a; continue;
 }
 0x43927a => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x50580cu32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4392ae => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004392e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4392e0); }
 let mut pc: u32 = 0x4392e0;
 loop { match pc {
 0x4392e0 => {
  { let v: u32 = cpu.r32(0x5057f0u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x439422; continue; }
  pc = 0x4392f0; continue;
 }
 0x4392f0 => {
  { cpu.sub16(cpu.r16(0x10u32.wrapping_add(cpu.esp)), 0x102u16); }
  if !cpu.zf { pc = 0x439422; continue; }
  pc = 0x4392fd; continue;
 }
 0x4392fd => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x439311); f_0047efa0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x439422; continue; }
  pc = 0x43931c; continue;
 }
 0x43931c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43932b); f_004390d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x439422; continue; }
  pc = 0x439336; continue;
 }
 0x439336 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x439422; continue; }
  pc = 0x439348; continue;
 }
 0x439348 => {
  cpu.poll(); pc = cpu.r32(0x439428u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x43934f => {
  { let v: u32 = 0x50580cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4c4104u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4393a8 => {
  { let v: u32 = 0x5058aeu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x50580cu32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4c40fcu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x5058aeu32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x4393f0; continue;
 }
 0x4393f0 => {
  { let v: u32 = 0x50580cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.eax; cpu.w32(0x5057f0u32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439422 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439440); }
 let mut pc: u32 = 0x439440;
 loop { match pc {
 0x439440 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x439444; continue;
 }
 0x439444 => {
  { cpu.sub8((cpu.edx as u8), 0xau8); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esp), v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x439536; continue; }
  pc = 0x439451; continue;
 }
 0x439451 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5056b0u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x439472; continue; }
  pc = 0x43946e; continue;
 }
 0x43946e => {
  { let v: u8 = cpu.inc8((cpu.edx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = 0x439444; continue;
 }
 0x439472 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0x5056b0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5056b0u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x4394bb; continue; }
  pc = 0x43949a; continue;
 }
 0x43949a => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x390u32; cpu.push(v); }
  { let v = 0x4c4108u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x4394b3); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4394bb => {
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5056c8u32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5056b8u32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5056bcu32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x5056b4u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x439518); f_004472f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43953b; continue; }
  pc = 0x43951f; continue;
 }
 0x43951f => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x3a8u32; cpu.push(v); }
  { let v = 0x4c1788u32; cpu.push(v); }
  cpu.push(0x439533); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x439536; continue;
 }
 0x439536 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43953b => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439550); }
 let mut pc: u32 = 0x439550;
 loop { match pc {
 0x439550 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x4395cd; continue; }
  pc = 0x439558; continue;
 }
 0x439558 => {
  { cpu.sub32(cpu.ecx, 0xau32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4395cd; continue; }
  pc = 0x43955d; continue;
 }
 0x43955d => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5056b0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x439590; continue; }
  pc = 0x439571; continue;
 }
 0x439571 => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x3d1u32; cpu.push(v); }
  { let v = 0x4c4128u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43958a); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439590 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5056b0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x5056b4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4395a6); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4395c7; continue; }
  pc = 0x4395ad; continue;
 }
 0x4395ad => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x3e1u32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x4395c1); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4395c7 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4395cd => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x3c7u32; cpu.push(v); }
  { let v = 0x4c4118u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x4395e6); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004395f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4395f0); }
 let mut pc: u32 = 0x4395f0;
 loop { match pc {
 0x4395f0 => {
  { let v: u32 = 0x5056b0u32; cpu.eax = v; }
  pc = 0x4395f5; continue;
 }
 0x4395f5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x1cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x5057c8u32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x4395f5; continue; }
  pc = 0x439605; continue;
 }
 0x439605 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439610); }
 let mut pc: u32 = 0x439610;
 loop { match pc {
 0x439610 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x439866; continue; }
  pc = 0x439625; continue;
 }
 0x439625 => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x439866; continue; }
  pc = 0x43962e; continue;
 }
 0x43962e => {
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 3u32); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 2u32); cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x5056b0u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x439866; continue; }
  pc = 0x439644; continue;
 }
 0x439644 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x439660; continue; }
  pc = 0x43964c; continue;
 }
 0x43964c => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x432u32; cpu.push(v); }
  { let v = 0x4c4150u32; cpu.push(v); }
  pc = 0x439875; continue;
 }
 0x439660 => {
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4c4144u32; cpu.esi = v; }
  cpu.push(0x43966e); f_00453df0(cpu);
  pc = 0x43966e; continue;
 }
 0x43966e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x439692; continue; }
  pc = 0x439676; continue;
 }
 0x439676 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x43968e; continue; }
  pc = 0x43967a; continue;
 }
 0x43967a => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x439692; continue; }
  pc = 0x439684; continue;
 }
 0x439684 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x43966e; continue; }
  pc = 0x43968e; continue;
 }
 0x43968e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x439697; continue;
 }
 0x439692 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x439697; continue;
 }
 0x439697 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4396a3; continue; }
  pc = 0x43969b; continue;
 }
 0x43969b => {
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x4396a3; continue;
 }
 0x4396a3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x439777; continue; }
  pc = 0x4396b3; continue;
 }
 0x4396b3 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x439720; continue; }
  pc = 0x4396bb; continue;
 }
 0x4396bb => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u16 = cpu.r8(0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(1))) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(1))) as u16; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4396da); f_004807c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x439714; continue; }
  pc = 0x4396e1; continue;
 }
 0x4396e1 => {
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  if !cpu.zf { pc = 0x4396ee; continue; }
  pc = 0x4396e6; continue;
 }
 0x4396e6 => {
  { let v: u32 = cpu.r32(0x5056b8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x439759; continue;
 }
 0x4396ee => {
  if cpu.cf { pc = 0x43975b; continue; }
  pc = 0x4396f0; continue;
 }
 0x4396f0 => {
  { let v: u32 = cpu.r32(0x5056b4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x20u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x439751; continue;
 }
 0x439714 => {
  cpu.push(0x439719); f_00439b00(cpu);
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  pc = 0x439764; continue;
 }
 0x439720 => {
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  if !cpu.zf { pc = 0x43972d; continue; }
  pc = 0x439725; continue;
 }
 0x439725 => {
  { let v: u32 = cpu.r32(0x5056b8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x439759; continue;
 }
 0x43972d => {
  if cpu.cf { pc = 0x43975b; continue; }
  pc = 0x43972f; continue;
 }
 0x43972f => {
  { let v: u32 = cpu.r32(0x5056b4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax.wrapping_mul(2))); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x20u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x439751; continue;
 }
 0x439751 => {
  cpu.push(0x439756); f_004461c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x439759; continue;
 }
 0x439759 => {
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  pc = 0x43975b; continue;
 }
 0x43975b => {
  { let v: u32 = cpu.r32(0x5056bcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x439764; continue;
 }
 0x439764 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { cpu.poll(); pc = 0x4396b3; continue; }
  pc = 0x439777; continue;
 }
 0x439777 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43978e; continue; }
  pc = 0x439780; continue;
 }
 0x439780 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x43978e; continue;
 }
 0x43978e => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x439797; continue; }
  pc = 0x439793; continue;
 }
 0x439793 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)).wrapping_sub(cpu.esi); cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x439797; continue;
 }
 0x439797 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x439859; continue; }
  pc = 0x4397ab; continue;
 }
 0x4397ab => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x4397b7; continue;
 }
 0x4397b7 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x439821; continue; }
  pc = 0x4397bf; continue;
 }
 0x4397bf => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u16 = cpu.r8(0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))) as u16; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4397de); f_004807c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x439803; continue; }
  pc = 0x4397e5; continue;
 }
 0x4397e5 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x43983d; continue;
 }
 0x439803 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x439819); f_00439890(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  pc = 0x439846; continue;
 }
 0x439821 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x43983d; continue;
 }
 0x43983d => {
  cpu.push(0x439842); f_004399c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x439846; continue;
 }
 0x439846 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { cpu.poll(); pc = 0x4397b7; continue; }
  pc = 0x439859; continue;
 }
 0x439859 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439866 => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x42cu32; cpu.push(v); }
  { let v = 0x4c3008u32; cpu.push(v); }
  pc = 0x439875; continue;
 }
 0x439875 => {
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43987f); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439890); }
 let mut pc: u32 = 0x439890;
 loop { match pc {
 0x439890 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4398a1); f_00447b50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  pc = 0x4398c5; continue;
 }
 0x4398c5 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x13u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.shl32(cpu.ebx, 2u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43998c; continue; }
  pc = 0x4398fd; continue;
 }
 0x4398fd => {
  { cpu.and8(cpu.r8(0x13u32.wrapping_add(cpu.esp)), 0x80u8); }
  if cpu.zf { pc = 0x439975; continue; }
  pc = 0x439904; continue;
 }
 0x439904 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x439971; continue; }
  pc = 0x439926; continue;
 }
 0x439926 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x2cu32.wrapping_add(cpu.esp))); }
  if (cpu.sf == cpu.of) { pc = 0x439971; continue; }
  pc = 0x43992c; continue;
 }
 0x43992c => {
  { cpu.sub32(cpu.edi, cpu.r32(0x20u32.wrapping_add(cpu.esp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x439971; continue; }
  pc = 0x439932; continue;
 }
 0x439932 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x28u32.wrapping_add(cpu.esp))); }
  if (cpu.sf == cpu.of) { pc = 0x439971; continue; }
  pc = 0x439938; continue;
 }
 0x439938 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  cpu.push(0x43994b); f_00461e70(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5056c0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5056c4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x439966); f_00463c40(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x439971; continue;
 }
 0x439971 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x439975; continue;
 }
 0x439975 => {
  { let v: u8 = cpu.r8(0x13u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shl8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x13u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4398fd; continue; }
  pc = 0x43998c; continue;
 }
 0x43998c => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x18u32); }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4398c5; continue; }
  pc = 0x43999a; continue;
 }
 0x43999a => {
  cpu.push(0x43999f); f_00439b00(cpu);
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004399c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4399c0); }
 let mut pc: u32 = 0x4399c0;
 loop { match pc {
 0x4399c0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4399ee; continue; }
  pc = 0x4399cd; continue;
 }
 0x4399cd => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x546u32; cpu.push(v); }
  { let v = 0x4c4168u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x4399e6); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4399ee => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  if cpu.cf { pc = 0x439af6; continue; }
  pc = 0x4399fb; continue;
 }
 0x4399fb => {
  if cpu.zf { pc = 0x439ad4; continue; }
  pc = 0x439a01; continue;
 }
 0x439a01 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5056b4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax.wrapping_mul(2))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x439a43); f_00446220(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5056b4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x439a67); f_00446200(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5056c4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x20u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5056c0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5056b4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x439a9f); f_00447900(cpu);
  { let v: u32 = cpu.r32(0x5056b4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x439abc); f_004461c0(cpu);
  { let v: u32 = cpu.r32(0x5056bcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439ad4 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5056b8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5056bcu32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x439af6; continue;
 }
 0x439af6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439b00); }
 let mut pc: u32 = 0x439b00;
 loop { match pc {
 0x439b00 => {
  { let v: u32 = 0xcu32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439b10); }
 let mut pc: u32 = 0x439b10;
 loop { match pc {
 0x439b10 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if !cpu.cf { pc = 0x439b1d; continue; }
  pc = 0x439b19; continue;
 }
 0x439b19 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439b1d => {
  if cpu.zf { pc = 0x439b5c; continue; }
  pc = 0x439b1f; continue;
 }
 0x439b1f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5056b4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ecx.wrapping_mul(2))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x439b4f); f_004461c0(cpu);
  { let v: u32 = cpu.r32(0x5056bcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439b5c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5056b8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5056bcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439b80); }
 let mut pc: u32 = 0x439b80;
 loop { match pc {
 0x439b80 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x4c4144u32; cpu.esi = v; }
  cpu.push(0x439b8c); f_00453df0(cpu);
  pc = 0x439b8c; continue;
 }
 0x439b8c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x439bb4; continue; }
  pc = 0x439b96; continue;
 }
 0x439b96 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x439bb0; continue; }
  pc = 0x439b9a; continue;
 }
 0x439b9a => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x439bb4; continue; }
  pc = 0x439ba6; continue;
 }
 0x439ba6 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x439b8c; continue; }
  pc = 0x439bb0; continue;
 }
 0x439bb0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x439bb9; continue;
 }
 0x439bb4 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x439bb9; continue;
 }
 0x439bb9 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x439bc5; continue; }
  pc = 0x439bbd; continue;
 }
 0x439bbd => {
  { let v: u32 = 0xcu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439bc5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5056c8u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439be0); }
 let mut pc: u32 = 0x439be0;
 loop { match pc {
 0x439be0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x439c3a; continue; }
  pc = 0x439be8; continue;
 }
 0x439be8 => {
  { cpu.sub32(cpu.ecx, 0xau32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x439c3a; continue; }
  pc = 0x439bed; continue;
 }
 0x439bed => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5056b0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x439c20; continue; }
  pc = 0x439c01; continue;
 }
 0x439c01 => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x5dfu32; cpu.push(v); }
  { let v = 0x4c41a0u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x439c1a); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439c20 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5056c0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5056c4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439c3a => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x5d5u32; cpu.push(v); }
  { let v = 0x4c417cu32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x439c53); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439c60); }
 let mut pc: u32 = 0x439c60;
 loop { match pc {
 0x439c60 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x439d4e; continue; }
  pc = 0x439c71; continue;
 }
 0x439c71 => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x439d4e; continue; }
  pc = 0x439c7a; continue;
 }
 0x439c7a => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5056b0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x439d4e; continue; }
  pc = 0x439c90; continue;
 }
 0x439c90 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0x4c4144u32; cpu.esi = v; }
  cpu.push(0x439c9e); f_00453df0(cpu);
  pc = 0x439c9e; continue;
 }
 0x439c9e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x439cc6; continue; }
  pc = 0x439ca8; continue;
 }
 0x439ca8 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x439cc2; continue; }
  pc = 0x439cac; continue;
 }
 0x439cac => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x439cc6; continue; }
  pc = 0x439cb8; continue;
 }
 0x439cb8 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x439c9e; continue; }
  pc = 0x439cc2; continue;
 }
 0x439cc2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x439ccb; continue;
 }
 0x439cc6 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x439ccb; continue;
 }
 0x439ccb => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x439d3d; continue; }
  pc = 0x439ce0; continue;
 }
 0x439ce0 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x439d1c; continue; }
  pc = 0x439ce4; continue;
 }
 0x439ce4 => {
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))) as u16; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r8(0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x439cff); f_004807c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x439d12; continue; }
  pc = 0x439d06; continue;
 }
 0x439d06 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x439d26; continue;
 }
 0x439d12 => {
  cpu.push(0x439d17); f_00439b00(cpu);
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x439d30; continue;
 }
 0x439d1c => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x439d26; continue;
 }
 0x439d26 => {
  cpu.push(0x439d2b); f_00439b10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  pc = 0x439d30; continue;
 }
 0x439d30 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { cpu.poll(); pc = 0x439ce0; continue; }
  pc = 0x439d3d; continue;
 }
 0x439d3d => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439d4e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439d60); }
 let mut pc: u32 = 0x439d60;
 loop { match pc {
 0x439d60 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x4c41ccu32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x439d72); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5057e8u32; cpu.push(v); }
  cpu.push(0x439d80); f_00439440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x439da1; continue; }
  pc = 0x439d87; continue;
 }
 0x439d87 => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x659u32; cpu.push(v); }
  { let v = 0x4c41bcu32; cpu.push(v); }
  cpu.push(0x439d9b); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439da1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x4c41b0u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x439db3); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5057ecu32; cpu.push(v); }
  cpu.push(0x439dc1); f_00439440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x439de2; continue; }
  pc = 0x439dc8; continue;
 }
 0x439dc8 => {
  { let v = 0x4c40bcu32; cpu.push(v); }
  { let v = 0x663u32; cpu.push(v); }
  { let v = 0x4c41bcu32; cpu.push(v); }
  cpu.push(0x439ddc); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439de2 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439df0); }
 let mut pc: u32 = 0x439df0;
 loop { match pc {
 0x439df0 => {
  { let v: u32 = cpu.r32(0x5057e8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x439dfb); f_00439550(cpu);
  { let v: u32 = cpu.r32(0x5057ecu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x439e0a); f_00439550(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439e20); }
 let mut pc: u32 = 0x439e20;
 loop { match pc {
 0x439e20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  if cpu.zf { pc = 0x439e36; continue; }
  pc = 0x439e29; continue;
 }
 0x439e29 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x439e30; continue; }
  pc = 0x439e2c; continue;
 }
 0x439e2c => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439e30 => {
  { let v: u32 = cpu.r32(0x5057ecu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439e36 => {
  { let v: u32 = cpu.r32(0x5057e8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00439e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x439e40); }
 let mut pc: u32 = 0x439e40;
 loop { match pc {
 0x439e40 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x43a004; continue; }
  pc = 0x439e50; continue;
 }
 0x439e50 => {
  { cpu.sub32(cpu.edx, 0x1eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43a004; continue; }
  pc = 0x439e59; continue;
 }
 0x439e59 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x508bc0u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x439e99; continue; }
  pc = 0x439e76; continue;
 }
 0x439e76 => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x90u32; cpu.push(v); }
  { let v = 0x4c41e8u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x439e8f); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439e99 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x508bc0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x508bd4u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x508bc4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x508bc8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x63u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x508c23u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x62u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x508c22u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x508c14u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x68u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x508c28u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x69u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x508c29u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x6du32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x508c2du32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x439f33; continue; }
  pc = 0x439f1f; continue;
 }
 0x439f1f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x508bccu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x508bd0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x439f65; continue;
 }
 0x439f33 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x508c24u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x439f3f); f_0043a9d0(cpu);
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x508bccu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x439f58); f_004461e0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x508bd0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x439f65; continue;
 }
 0x439f65 => {
  { let v: u16 = cpu.r16(0x60u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x508c20u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x58u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x508c18u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x5au32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x508c1au32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x5cu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x508c1cu32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x5eu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x508c1eu32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x6eu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x508c2eu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x6fu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x439fca; continue; }
  pc = 0x439fad; continue;
 }
 0x439fad => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x439fb3); f_0043a9d0(cpu);
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x508c2fu32.wrapping_add(cpu.ebx), v); }
  pc = 0x439fd0; continue;
 }
 0x439fca => {
  { let v: u32 = cpu.eax; cpu.w32(0x508c2fu32.wrapping_add(cpu.ebx), v); }
  pc = 0x439fd0; continue;
 }
 0x439fd0 => {
  { let v: u32 = cpu.r32(0x73u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0xffffffffu32); }
  if !cpu.zf { pc = 0x439ff4; continue; }
  pc = 0x439fd8; continue;
 }
 0x439fd8 => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x439fde); f_0043aaa0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0xau32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x508c33u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x439ff4 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x508c33u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a004 => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x86u32; cpu.push(v); }
  { let v = 0x4c3008u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43a01d); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043a030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43a030); }
 let mut pc: u32 = 0x43a030;
 loop { match pc {
 0x43a030 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x43a62d; continue; }
  pc = 0x43a040; continue;
 }
 0x43a040 => {
  { cpu.sub32(cpu.eax, 0x1eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43a62d; continue; }
  pc = 0x43a049; continue;
 }
 0x43a049 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x508bc0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x43a06d; continue; }
  pc = 0x43a063; continue;
 }
 0x43a063 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a06d => {
  { let v: u32 = cpu.r32(0x509a30u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x43a07e; continue; }
  pc = 0x43a079; continue;
 }
 0x43a079 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  pc = 0x43a07e; continue;
 }
 0x43a07e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x508c23u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x43a2ab; continue; }
  pc = 0x43a08f; continue;
 }
 0x43a08f => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x43a223; continue; }
  pc = 0x43a096; continue;
 }
 0x43a096 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x43a623; continue; }
  pc = 0x43a09f; continue;
 }
 0x43a09f => {
  { let v: u32 = cpu.r32(0x508bc4u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x508bc8u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = 0x3u32; cpu.push(v); }
  if cpu.zf { pc = 0x43a16c; continue; }
  pc = 0x43a0b5; continue;
 }
 0x43a0b5 => {
  cpu.push(0x43a0ba); f_00461e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x43a0c5); f_00461e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43a0d0); f_00461e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x43a0db); f_00461e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a0e4); f_00447b20(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x508c14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a0fd); f_00439be0(cpu);
  { let v: u16 = cpu.r16(0x508c1eu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x508c1cu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x508c2eu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c1au32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c20u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c33u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c2fu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xfu32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x508bd4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43a152); f_00439610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43a623; continue; }
  pc = 0x43a15d; continue;
 }
 0x43a15d => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x1fbu32; cpu.push(v); }
  pc = 0x43a616; continue;
 }
 0x43a16c => {
  cpu.push(0x43a171); f_00461e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x43a17c); f_00461e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43a187); f_00461e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x43a192); f_00461e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a19b); f_00447b20(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x508c14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43a1b4); f_00439be0(cpu);
  { let v: u16 = cpu.r16(0x508c1eu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x508c1cu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x508c2eu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c1au32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c18u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c33u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c2fu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0xfu32.wrapping_add(cpu.edx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x508bd4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a209); f_00439610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43a623; continue; }
  pc = 0x43a214; continue;
 }
 0x43a214 => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x21eu32; cpu.push(v); }
  pc = 0x43a616; continue;
 }
 0x43a223 => {
  { let v: u32 = cpu.r32(0x508bccu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x508bc8u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x508bc4u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.r32(0x508bd0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x43a278; continue; }
  pc = 0x43a243; continue;
 }
 0x43a243 => {
  cpu.push(0x43a248); f_00447b20(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x508c24u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u8 = cpu.inc8((cpu.edx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a26b); f_004475d0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a278 => {
  cpu.push(0x43a27d); f_00447b20(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x508c24u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a29e); f_004475d0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a2ab => {
  { let v: u32 = cpu.r32(0x508bc4u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43a4ab; continue; }
  pc = 0x43a2b9; continue;
 }
 0x43a2b9 => {
  { let v: u32 = cpu.r32(0x508bd0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x508bccu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x508bc8u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43a2d8); f_00447b20(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x508c24u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x3u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43a2fd); f_004475d0(cpu);
  { let v: u32 = cpu.r32(0x508c24u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x3u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a315); f_004461c0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x508c28u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x2u32); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43a391; continue; }
  pc = 0x43a334; continue;
 }
 0x43a334 => {
  { let v: u8 = cpu.r8(0x508c24u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x5u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43a352); f_004475d0(cpu);
  { let v: u32 = cpu.r32(0x508c24u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x5u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a36a); f_004461c0(cpu);
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x508c28u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x2u32); cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43a334; continue; }
  pc = 0x43a391; continue;
 }
 0x43a391 => {
  { let v: u8 = cpu.r8(0x508c24u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x4u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43a3af); f_004475d0(cpu);
  { let v: u32 = cpu.r32(0x508c14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a3c0); f_00439be0(cpu);
  { let v: u32 = cpu.r32(0x508c29u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43a43d; continue; }
  pc = 0x43a3cd; continue;
 }
 0x43a3cd => {
  { let v: u16 = cpu.r16(0x508c1eu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x508c1cu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x508c2eu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c1au32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c20u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c33u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c2fu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x508bd4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a423); f_00439610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43a623; continue; }
  pc = 0x43a42e; continue;
 }
 0x43a42e => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x17cu32; cpu.push(v); }
  pc = 0x43a616; continue;
 }
 0x43a43d => {
  { let v: u16 = cpu.r16(0x508c1eu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x508c1cu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x508c2eu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c1au32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c18u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c33u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c2fu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x508bd4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a491); f_00439610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43a623; continue; }
  pc = 0x43a49c; continue;
 }
 0x43a49c => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x194u32; cpu.push(v); }
  pc = 0x43a616; continue;
 }
 0x43a4ab => {
  { let v: u32 = cpu.r32(0x508bd0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x508bccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x508bc8u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43a4ca); f_00447b20(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x508c24u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a4eb); f_004475d0(cpu);
  { let v: u32 = cpu.r32(0x508c24u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x3u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43a504); f_004461c0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x508c28u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x2u32); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43a581; continue; }
  pc = 0x43a523; continue;
 }
 0x43a523 => {
  { let v: u8 = cpu.r8(0x508c24u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = (cpu.edx as u8).wrapping_add(0x2u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a540); f_004475d0(cpu);
  { let v: u32 = cpu.r32(0x508c24u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43a559); f_004461c0(cpu);
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u8 = cpu.inc8((cpu.edx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x508c28u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43a523; continue; }
  pc = 0x43a581; continue;
 }
 0x43a581 => {
  { let v: u8 = cpu.r8(0x508c24u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.inc8((cpu.edx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a59d); f_004475d0(cpu);
  { let v: u32 = cpu.r32(0x508c14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a5ae); f_00439be0(cpu);
  { let v: u16 = cpu.r16(0x508c1eu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x508c1cu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x508c2eu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c1au32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = cpu.r16(0x508c18u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c33u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c2fu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x508c14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x508bd4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a605); f_00439610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43a623; continue; }
  pc = 0x43a60c; continue;
 }
 0x43a60c => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x1c5u32; cpu.push(v); }
  pc = 0x43a616; continue;
 }
 0x43a616 => {
  { let v = 0x4c4230u32; cpu.push(v); }
  cpu.push(0x43a620); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x43a623; continue;
 }
 0x43a623 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a62d => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0xf7u32; cpu.push(v); }
  { let v = 0x4c421cu32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43a646); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043a650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43a650); }
 let mut pc: u32 = 0x43a650;
 loop { match pc {
 0x43a650 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x508bc4u32; cpu.ecx = v; }
  pc = 0x43a66a; continue;
 }
 0x43a66a => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)), 0x1u32); }
  if !cpu.zf { pc = 0x43a6e9; continue; }
  pc = 0x43a670; continue;
 }
 0x43a670 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x5eu32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebp); cpu.eax = v; }
  if cpu.zf { pc = 0x43a6ca; continue; }
  pc = 0x43a679; continue;
 }
 0x43a679 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x43a6e9; continue; }
  pc = 0x43a67c; continue;
 }
 0x43a67c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 1u32); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ebp, 1u32); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.imul2_32(cpu.ebp, cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r64(0x14u32.wrapping_add(cpu.esp)) as i64 as f64); cpu.fpush(v); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = (cpu.r64(0x1cu32.wrapping_add(cpu.esp)) as i64 as f64); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x43a70c; continue; }
  pc = 0x43a6c8; continue;
 }
 0x43a6c8 => {
  pc = 0x43a6e9; continue;
 }
 0x43a6ca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43a6e9; continue; }
  pc = 0x43a6d0; continue;
 }
 0x43a6d0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43a6e9; continue; }
  pc = 0x43a6d9; continue;
 }
 0x43a6d9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43a6e9; continue; }
  pc = 0x43a6e0; continue;
 }
 0x43a6e0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43a70c; continue; }
  pc = 0x43a6e9; continue;
 }
 0x43a6e9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x77u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0x5099b6u32); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x43a66a; continue; }
  pc = 0x43a701; continue;
 }
 0x43a701 => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a70c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043a720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43a720); }
 let mut pc: u32 = 0x43a720;
 loop { match pc {
 0x43a720 => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509a30u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x509a34u32, v); }
  cpu.push(0x43a732); f_0043a830(cpu);
  cpu.push(0x43a737); f_0043aad0(cpu);
  { let v = 0x4c4240u32; cpu.push(v); }
  { let v = 0x1388u32; cpu.push(v); }
  { let v = 0x509a38u32; cpu.push(v); }
  cpu.push(0x43a74b); f_0044af30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43a76c; continue; }
  pc = 0x43a752; continue;
 }
 0x43a752 => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x28eu32; cpu.push(v); }
  { let v = 0x4bf090u32; cpu.push(v); }
  cpu.push(0x43a766); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a76c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x508bb8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a77b); f_004472f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43a79c; continue; }
  pc = 0x43a782; continue;
 }
 0x43a782 => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x298u32; cpu.push(v); }
  { let v = 0x4c1788u32; cpu.push(v); }
  cpu.push(0x43a796); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a79c => {
  { let v: u32 = cpu.r32(0x508bb8u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x508bbcu32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043a7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43a7c0); }
 let mut pc: u32 = 0x43a7c0;
 loop { match pc {
 0x43a7c0 => {
  cpu.push(0x43a7c5); f_0043a830(cpu);
  { let v: u32 = cpu.r32(0x509a38u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a7d0); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43a7f1; continue; }
  pc = 0x43a7d7; continue;
 }
 0x43a7d7 => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x2b6u32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43a7eb); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a7f1 => {
  { let v: u32 = cpu.r32(0x508bb8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a7fd); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43a81e; continue; }
  pc = 0x43a804; continue;
 }
 0x43a804 => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x2bcu32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43a818); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a81e => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043a830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43a830); }
 let mut pc: u32 = 0x43a830;
 loop { match pc {
 0x43a830 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x508c2du32; cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  pc = 0x43a83d; continue;
 }
 0x43a83d => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffff93u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xfffffff6u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff7u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x77u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x509a1fu32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x43a83d; continue; }
  pc = 0x43a852; continue;
 }
 0x43a852 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x509a34u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043a860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43a860); }
 let mut pc: u32 = 0x43a860;
 loop { match pc {
 0x43a860 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x43a8a2; continue; }
  pc = 0x43a86a; continue;
 }
 0x43a86a => {
  { cpu.sub32(cpu.eax, 0x1eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43a8a2; continue; }
  pc = 0x43a86f; continue;
 }
 0x43a86f => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x508bc0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x508c2du32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0x2u8; cpu.w8(0x508c23u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x508c24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a8a2 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043a8b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43a8b0); }
 let mut pc: u32 = 0x43a8b0;
 loop { match pc {
 0x43a8b0 => {
  { let v: u32 = cpu.r32(0x5057f0u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43a8c3; continue; }
  pc = 0x43a8bc; continue;
 }
 0x43a8bc => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a8c3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  if !cpu.zf { pc = 0x43a8dc; continue; }
  pc = 0x43a8d5; continue;
 }
 0x43a8d5 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a8dc => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a8eb); f_0043a650(cpu);
  { let v: u32 = cpu.r32(0x509a34u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x509a30u32, v); }
  if cpu.zf { pc = 0x43a941; continue; }
  pc = 0x43a8fe; continue;
 }
 0x43a8fe => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x43a96a; continue; }
  pc = 0x43a902; continue;
 }
 0x43a902 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x43a91b; continue; }
  pc = 0x43a90b; continue;
 }
 0x43a90b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a913); f_0043a030(cpu);
  { let v: u32 = cpu.r32(0x509a30u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43a91b; continue;
 }
 0x43a91b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a923); f_0043a030(cpu);
  { let v: u32 = cpu.r32(0x509a30u32); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x509a34u32, v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x509a30u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a941 => {
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x43a96a; continue; }
  pc = 0x43a946; continue;
 }
 0x43a946 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43a952); f_0043a030(cpu);
  { let v: u32 = 0xffffffffu32; cpu.w32(0x509a34u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x509a30u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x43a96a; continue;
 }
 0x43a96a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043a970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43a970); }
 let mut pc: u32 = 0x43a970;
 loop { match pc {
 0x43a970 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x43a997; continue; }
  pc = 0x43a979; continue;
 }
 0x43a979 => {
  { let v = 0x4c41fcu32; cpu.push(v); }
  { let v = 0x347u32; cpu.push(v); }
  { let v = 0x4c4260u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43a992); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43a997 => {
  { let v: u32 = cpu.r32(0x509a34u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x43a9b1; continue; }
  pc = 0x43a9a6; continue;
 }
 0x43a9a6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43a9ae); f_0043a030(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43a9b1; continue;
 }
 0x43a9b1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43a9bd); f_0043a030(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x509a34u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x509a30u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043a9d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43a9d0); }
 let mut pc: u32 = 0x43a9d0;
 loop { match pc {
 0x43a9d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x508c2du32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x43aa76; continue; }
  pc = 0x43a9f4; continue;
 }
 0x43a9f4 => {
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x508c24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43aa08); f_004461c0(cpu);
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x508c28u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.ebx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x2u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43aa58; continue; }
  pc = 0x43aa1e; continue;
 }
 0x43aa1e => {
  { let v: u32 = cpu.r32(0x508c24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43aa34); f_004461c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u8 = cpu.inc8((cpu.ebx as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x508c28u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43aa1e; continue; }
  pc = 0x43aa58; continue;
 }
 0x43aa58 => {
  { let v: u32 = cpu.r32(0x508c24u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43aa6b); f_004461c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43aa76 => {
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x508c24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43aa89); f_004461c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043aaa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43aaa0); }
 let mut pc: u32 = 0x43aaa0;
 loop { match pc {
 0x43aaa0 => {
  { let v: u32 = cpu.r32(0x508bbcu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x508c24u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43aac4); f_004461c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043aad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43aad0); }
 let mut pc: u32 = 0x43aad0;
 loop { match pc {
 0x43aad0 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x509a34u32, v); }
  { let v: u32 = 0xfffffffeu32; cpu.w32(0x509a30u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043aaf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43aaf0); }
 let mut pc: u32 = 0x43aaf0;
 loop { match pc {
 0x43aaf0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509a34u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x43ab07; continue; }
  pc = 0x43ab01; continue;
 }
 0x43ab01 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x509a34u32, v); }
  pc = 0x43ab07; continue;
 }
 0x43ab07 => {
  { cpu.sub32(cpu.r32(0x509a30u32), cpu.eax); }
  if !cpu.zf { pc = 0x43ab15; continue; }
  pc = 0x43ab0f; continue;
 }
 0x43ab0f => {
  { let v: u32 = cpu.ecx; cpu.w32(0x509a30u32, v); }
  pc = 0x43ab15; continue;
 }
 0x43ab15 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x508bc0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ab30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ab30); }
 let mut pc: u32 = 0x43ab30;
 loop { match pc {
 0x43ab30 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x508bc0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ab50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ab50); }
 let mut pc: u32 = 0x43ab50;
 loop { match pc {
 0x43ab50 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x508bc0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ab70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ab70); }
 let mut pc: u32 = 0x43ab70;
 loop { match pc {
 0x43ab70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x508bd4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ab90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ab90); }
 let mut pc: u32 = 0x43ab90;
 loop { match pc {
 0x43ab90 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x508c23u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043abb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43abb0); }
 let mut pc: u32 = 0x43abb0;
 loop { match pc {
 0x43abb0 => {
  { let v: u32 = cpu.r32(0x5057f0u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43ac02; continue; }
  pc = 0x43abba; continue;
 }
 0x43abba => {
  { let v: u32 = cpu.r32(0x509a30u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1eu32); }
  if (cpu.sf == cpu.of) { pc = 0x43abca; continue; }
  pc = 0x43abc5; continue;
 }
 0x43abc5 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x43abcc; continue;
 }
 0x43abca => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43abcc; continue;
 }
 0x43abcc => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x43ac02; continue; }
  pc = 0x43abd0; continue;
 }
 0x43abd0 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x508bc0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x43abfb; continue; }
  pc = 0x43abe8; continue;
 }
 0x43abe8 => {
  { cpu.sub32(cpu.eax, 0x1eu32); }
  if (cpu.sf == cpu.of) { pc = 0x43abf0; continue; }
  pc = 0x43abed; continue;
 }
 0x43abed => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x43abf2; continue;
 }
 0x43abf0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43abf2; continue;
 }
 0x43abf2 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x43abd0; continue; }
  pc = 0x43abf6; continue;
 }
 0x43abf6 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43abfb => {
  { let v: u32 = cpu.eax; cpu.w32(0x509a30u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ac02 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ac10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ac10); }
 let mut pc: u32 = 0x43ac10;
 loop { match pc {
 0x43ac10 => {
  { let v: u32 = cpu.r32(0x5057f0u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43ac64; continue; }
  pc = 0x43ac1a; continue;
 }
 0x43ac1a => {
  { let v: u32 = cpu.r32(0x509a30u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43ac2c; continue; }
  pc = 0x43ac27; continue;
 }
 0x43ac27 => {
  { let v: u32 = 0x1du32; cpu.eax = v; }
  pc = 0x43ac2c; continue;
 }
 0x43ac2c => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x43ac64; continue; }
  pc = 0x43ac30; continue;
 }
 0x43ac30 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x508bc0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x43ac5d; continue; }
  pc = 0x43ac48; continue;
 }
 0x43ac48 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43ac4f; continue; }
  pc = 0x43ac4c; continue;
 }
 0x43ac4c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x43ac54; continue;
 }
 0x43ac4f => {
  { let v: u32 = 0x1du32; cpu.eax = v; }
  pc = 0x43ac54; continue;
 }
 0x43ac54 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x43ac30; continue; }
  pc = 0x43ac58; continue;
 }
 0x43ac58 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ac5d => {
  { let v: u32 = cpu.eax; cpu.w32(0x509a30u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ac64 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ac70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ac70); }
 let mut pc: u32 = 0x43ac70;
 loop { match pc {
 0x43ac70 => {
  { let v: u32 = cpu.r32(0x509a30u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ac80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ac80); }
 let mut pc: u32 = 0x43ac80;
 loop { match pc {
 0x43ac80 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43acc9; continue; }
  pc = 0x43ac88; continue;
 }
 0x43ac88 => {
  { cpu.sub32(cpu.eax, 0x1eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43acc9; continue; }
  pc = 0x43ac8d; continue;
 }
 0x43ac8d => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x508bc0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43acc9; continue; }
  pc = 0x43aca7; continue;
 }
 0x43aca7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x43acb5; continue; }
  pc = 0x43acaf; continue;
 }
 0x43acaf => {
  { let v: u32 = cpu.ecx; cpu.w32(0x508bc4u32.wrapping_add(cpu.eax), v); }
  pc = 0x43acb5; continue;
 }
 0x43acb5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x43acc3; continue; }
  pc = 0x43acbd; continue;
 }
 0x43acbd => {
  { let v: u32 = cpu.ecx; cpu.w32(0x508bc8u32.wrapping_add(cpu.eax), v); }
  pc = 0x43acc3; continue;
 }
 0x43acc3 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43acc9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043acd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43acd0); }
 let mut pc: u32 = 0x43acd0;
 loop { match pc {
 0x43acd0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43ad15; continue; }
  pc = 0x43acd8; continue;
 }
 0x43acd8 => {
  { cpu.sub32(cpu.eax, 0x1eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43ad15; continue; }
  pc = 0x43acdd; continue;
 }
 0x43acdd => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x508bc0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43ad15; continue; }
  pc = 0x43acf7; continue;
 }
 0x43acf7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x508bc4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x508bc8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ad15 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ad20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ad20); }
 let mut pc: u32 = 0x43ad20;
 loop { match pc {
 0x43ad20 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43ad2c); f_0043b740(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x43ae76; continue; }
  pc = 0x43ad35; continue;
 }
 0x43ad35 => {
  if (cpu.cf || cpu.zf) { pc = 0x43ae52; continue; }
  pc = 0x43ad3b; continue;
 }
 0x43ad3b => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43ae52; continue; }
  pc = 0x43ad44; continue;
 }
 0x43ad44 => {
  { let v: u8 = 0x4u8; cpu.w8(0x509e30u32, v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0x509e20u32; cpu.ebx = v; }
  { let v: u32 = 0x509e33u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x509e83u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x43ad62; continue;
 }
 0x43ad62 => {
  { let v: u32 = 0x4c208cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x7d0u32; cpu.w32(0xccu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x509f04u32, v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x509f14u32, v); }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u8 = 0x3u8; cpu.w8(0x509efcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x43add1); f_0043b990(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x19u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509e30u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x14u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43ad62; continue; }
  pc = 0x43ae00; continue;
 }
 0x43ae00 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x509e32u32, v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x509f00u32, v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x509d18u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509f08u32, v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509f0cu32, v); }
  { let v: u32 = 0x1u32; cpu.w32(0x509f10u32, v); }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ae52 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = 0x4c4290u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43ae6b); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ae76 => {
  { let v: u8 = 0x1u8; cpu.w8(0x509e30u32, v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0x509e20u32; cpu.ebx = v; }
  { let v: u32 = 0x509e33u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x43ae8c; continue;
 }
 0x43ae8c => {
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x64u32; cpu.w32(0xccu32.wrapping_add(cpu.ebx), v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u8 = 0x1u8; cpu.w8(0x509f04u32, v); }
  { let v: u8 = 0x0u8; cpu.w8(0x509efcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x43aed4); f_0043b990(cpu);
  { let v: u32 = cpu.r32(0x509e30u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x14u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.ecx); }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43ae8c; continue; }
  pc = 0x43aef6; continue;
 }
 0x43aef6 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x509e32u32, v); }
  { let v: u8 = 0xffu8; cpu.w8(0x509e31u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x509f00u32, v); }
  { let v: u32 = 0x1u32; cpu.w32(0x509f08u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x509f0cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x509f10u32, v); }
  cpu.push(0x43af24); f_0043b760(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x43af57; continue; }
  pc = 0x43af27; continue;
 }
 0x43af27 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x43af7c; continue; }
  pc = 0x43af2a; continue;
 }
 0x43af2a => {
  { let v: u32 = 0x4c4288u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x509d18u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43af57 => {
  { let v: u32 = 0x4c4280u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x509d18u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x43af7c; continue;
 }
 0x43af7c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043af90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43af90); }
 let mut pc: u32 = 0x43af90;
 loop { match pc {
 0x43af90 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509f04u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043afa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43afa0); }
 let mut pc: u32 = 0x43afa0;
 loop { match pc {
 0x43afa0 => {
  { let v: u8 = cpu.r8(0x509f04u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043afb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43afb0); }
 let mut pc: u32 = 0x43afb0;
 loop { match pc {
 0x43afb0 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509f14u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043afc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43afc0); }
 let mut pc: u32 = 0x43afc0;
 loop { match pc {
 0x43afc0 => {
  cpu.push(0x43afc5); f_0043b700(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43afe0; continue; }
  pc = 0x43afca; continue;
 }
 0x43afca => {
  cpu.push(0x43afcf); f_0043b740(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x43afe0; continue; }
  pc = 0x43afd4; continue;
 }
 0x43afd4 => {
  cpu.push(0x43afd9); f_0043b1f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43afe0; continue; }
  pc = 0x43afdd; continue;
 }
 0x43afdd => {
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43afe0 => {
  { let v: u8 = cpu.r8(0x509f14u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043aff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43aff0); }
 let mut pc: u32 = 0x43aff0;
 loop { match pc {
 0x43aff0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b005; continue; }
  pc = 0x43aff8; continue;
 }
 0x43aff8 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b005; continue; }
  pc = 0x43affd; continue;
 }
 0x43affd => {
  { let v: u32 = cpu.r32(0x509eecu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b005 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b010); }
 let mut pc: u32 = 0x43b010;
 loop { match pc {
 0x43b010 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b057; continue; }
  pc = 0x43b018; continue;
 }
 0x43b018 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b057; continue; }
  pc = 0x43b01d; continue;
 }
 0x43b01d => {
  { let v: u32 = cpu.r32(0x509e20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43b057; continue; }
  pc = 0x43b028; continue;
 }
 0x43b028 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x509eecu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x509eecu32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { cpu.sub32(cpu.ecx, 0x2710u32); }
  if (cpu.cf || cpu.zf) { pc = 0x43b051; continue; }
  pc = 0x43b046; continue;
 }
 0x43b046 => {
  { let v: u32 = 0x2710u32; cpu.w32(0x509eecu32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  pc = 0x43b051; continue;
 }
 0x43b051 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b057 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b060); }
 let mut pc: u32 = 0x43b060;
 loop { match pc {
 0x43b060 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x43b096; continue; }
  pc = 0x43b068; continue;
 }
 0x43b068 => {
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b096; continue; }
  pc = 0x43b06d; continue;
 }
 0x43b06d => {
  { let v: u32 = cpu.r32(0x509e20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43b096; continue; }
  pc = 0x43b078; continue;
 }
 0x43b078 => {
  { let v: u32 = cpu.r32(0x509eecu32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x43b096; continue; }
  pc = 0x43b087; continue;
 }
 0x43b087 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509eecu32.wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b096 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b0a0); }
 let mut pc: u32 = 0x43b0a0;
 loop { match pc {
 0x43b0a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b0be; continue; }
  pc = 0x43b0a8; continue;
 }
 0x43b0a8 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b0be; continue; }
  pc = 0x43b0ad; continue;
 }
 0x43b0ad => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509eecu32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b0be => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b0d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b0d0); }
 let mut pc: u32 = 0x43b0d0;
 loop { match pc {
 0x43b0d0 => {
  { let v: u32 = cpu.r32(0x509f00u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b0e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b0e0); }
 let mut pc: u32 = 0x43b0e0;
 loop { match pc {
 0x43b0e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509f00u32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b0f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b0f0); }
 let mut pc: u32 = 0x43b0f0;
 loop { match pc {
 0x43b0f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b10f; continue; }
  pc = 0x43b0f8; continue;
 }
 0x43b0f8 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b10f; continue; }
  pc = 0x43b0fd; continue;
 }
 0x43b0fd => {
  { let v: u32 = cpu.r32(0x509e20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43b10f; continue; }
  pc = 0x43b108; continue;
 }
 0x43b108 => {
  { let v: u8 = cpu.r8(0x509efcu32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b10f => {
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b120); }
 let mut pc: u32 = 0x43b120;
 loop { match pc {
 0x43b120 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b14c; continue; }
  pc = 0x43b128; continue;
 }
 0x43b128 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b14c; continue; }
  pc = 0x43b12d; continue;
 }
 0x43b12d => {
  { let v: u32 = cpu.r32(0x509e20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43b14c; continue; }
  pc = 0x43b138; continue;
 }
 0x43b138 => {
  { let v: u8 = cpu.r8(0x509efcu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.dec8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x509efcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b14c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b150); }
 let mut pc: u32 = 0x43b150;
 loop { match pc {
 0x43b150 => {
  { let v: u32 = 0x509d18u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b160); }
 let mut pc: u32 = 0x43b160;
 loop { match pc {
 0x43b160 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xcu32); }
  if cpu.cf { pc = 0x43b16c; continue; }
  pc = 0x43b169; continue;
 }
 0x43b169 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b16c => {
  { let v: u32 = cpu.r32(0x509f18u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b180); }
 let mut pc: u32 = 0x43b180;
 loop { match pc {
 0x43b180 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xcu32); }
  if cpu.cf { pc = 0x43b18c; continue; }
  pc = 0x43b189; continue;
 }
 0x43b189 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b18c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f18u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b1a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b1a0); }
 let mut pc: u32 = 0x43b1a0;
 loop { match pc {
 0x43b1a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xcu32); }
  if cpu.cf { pc = 0x43b1ac; continue; }
  pc = 0x43b1a9; continue;
 }
 0x43b1a9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b1ac => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x509f18u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x509f18u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b1d0); }
 let mut pc: u32 = 0x43b1d0;
 loop { match pc {
 0x43b1d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509f08u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b1e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b1e0); }
 let mut pc: u32 = 0x43b1e0;
 loop { match pc {
 0x43b1e0 => {
  { let v: u32 = cpu.r32(0x509f08u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b1f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b1f0); }
 let mut pc: u32 = 0x43b1f0;
 loop { match pc {
 0x43b1f0 => {
  cpu.push(0x43b1f5); f_0043b1e0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43b227; continue; }
  pc = 0x43b1f9; continue;
 }
 0x43b1f9 => {
  cpu.push(0x43b1fe); f_0043b740(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x43b221; continue; }
  pc = 0x43b203; continue;
 }
 0x43b203 => {
  cpu.push(0x43b208); f_0043b740(cpu);
  { cpu.sub32(cpu.eax, 0x4u32); }
  if cpu.zf { pc = 0x43b221; continue; }
  pc = 0x43b20d; continue;
 }
 0x43b20d => {
  cpu.push(0x43b212); f_0043b740(cpu);
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x43b227; continue; }
  pc = 0x43b217; continue;
 }
 0x43b217 => {
  cpu.push(0x43b21c); f_0043b700(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43b227; continue; }
  pc = 0x43b221; continue;
 }
 0x43b221 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b227 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b230); }
 let mut pc: u32 = 0x43b230;
 loop { match pc {
 0x43b230 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509f0cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b240); }
 let mut pc: u32 = 0x43b240;
 loop { match pc {
 0x43b240 => {
  { let v: u32 = cpu.r32(0x509f08u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509f0cu32); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b260); }
 let mut pc: u32 = 0x43b260;
 loop { match pc {
 0x43b260 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509f10u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b270); }
 let mut pc: u32 = 0x43b270;
 loop { match pc {
 0x43b270 => {
  { let v: u32 = cpu.r32(0x509f10u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b280); }
 let mut pc: u32 = 0x43b280;
 loop { match pc {
 0x43b280 => {
  { let v: u8 = cpu.r8(0x509e1du32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b290); }
 let mut pc: u32 = 0x43b290;
 loop { match pc {
 0x43b290 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509e1du32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b2a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b2a0); }
 let mut pc: u32 = 0x43b2a0;
 loop { match pc {
 0x43b2a0 => {
  { let v: u8 = cpu.r8(0x509e1du32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xc8u8); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509e1du32, v); }
  if !cpu.zf { pc = 0x43b2b7; continue; }
  pc = 0x43b2b0; continue;
 }
 0x43b2b0 => {
  { let v: u8 = 0x0u8; cpu.w8(0x509e1du32, v); }
  pc = 0x43b2b7; continue;
 }
 0x43b2b7 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b2c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b2c0); }
 let mut pc: u32 = 0x43b2c0;
 loop { match pc {
 0x43b2c0 => {
  { let v: u8 = cpu.r8(0x509e32u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b2d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b2d0); }
 let mut pc: u32 = 0x43b2d0;
 loop { match pc {
 0x43b2d0 => {
  { let v: u8 = cpu.r8(0x509e31u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b2e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b2e0); }
 let mut pc: u32 = 0x43b2e0;
 loop { match pc {
 0x43b2e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b2ed; continue; }
  pc = 0x43b2e8; continue;
 }
 0x43b2e8 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43b2f7; continue; }
  pc = 0x43b2ed; continue;
 }
 0x43b2ed => {
  { cpu.sub32(cpu.eax, 0xffu32); }
  if cpu.zf { pc = 0x43b2f7; continue; }
  pc = 0x43b2f4; continue;
 }
 0x43b2f4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b2f7 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509e32u32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b310); }
 let mut pc: u32 = 0x43b310;
 loop { match pc {
 0x43b310 => {
  { let v: u32 = cpu.r32(0x509e30u32); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b320); }
 let mut pc: u32 = 0x43b320;
 loop { match pc {
 0x43b320 => {
  { let v: u8 = cpu.r8(0x509e32u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509e31u32, v); }
  if !cpu.zf { pc = 0x43b34a; continue; }
  pc = 0x43b32f; continue;
 }
 0x43b32f => {
  cpu.push(0x43b334); f_0043b410(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b3fe; continue; }
  pc = 0x43b33c; continue;
 }
 0x43b33c => {
  { let v: u8 = 0xffu8; cpu.w8(0x509e32u32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b34a => {
  cpu.push(0x43b34f); f_0043b310(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x509e32u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x43b3c3; continue; }
  pc = 0x43b35f; continue;
 }
 0x43b35f => {
  { let v: u32 = 0x5u32; cpu.esi = v; }
  pc = 0x43b364; continue;
 }
 0x43b364 => {
  { let v: u8 = cpu.inc8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509e32u32, v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509e20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43b3ae; continue; }
  pc = 0x43b37c; continue;
 }
 0x43b37c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x509f68u32.wrapping_add(cpu.edx.wrapping_mul(8))), cpu.esi); }
  if cpu.zf { pc = 0x43b3ae; continue; }
  pc = 0x43b388; continue;
 }
 0x43b388 => {
  cpu.push(0x43b38d); f_0043b1f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43b3fe; continue; }
  pc = 0x43b391; continue;
 }
 0x43b391 => {
  cpu.push(0x43b396); f_0043b280(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x43b3fe; continue; }
  pc = 0x43b39a; continue;
 }
 0x43b39a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x509e32u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43b3a7); f_00477bf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b3fe; continue; }
  pc = 0x43b3ae; continue;
 }
 0x43b3ae => {
  cpu.push(0x43b3b3); f_0043b310(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x509e32u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43b364; continue; }
  pc = 0x43b3c3; continue;
 }
 0x43b3c3 => {
  { let v: u32 = cpu.r32(0x509f08u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43b3da; continue; }
  pc = 0x43b3cc; continue;
 }
 0x43b3cc => {
  { let v: u8 = 0xffu8; cpu.w8(0x509e32u32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b3da => {
  cpu.push(0x43b3df); f_0043b410(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b3fe; continue; }
  pc = 0x43b3e3; continue;
 }
 0x43b3e3 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x47fu32; cpu.push(v); }
  { let v = 0x4c42e4u32; cpu.push(v); }
  cpu.push(0x43b3f7); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b3fe => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b410); }
 let mut pc: u32 = 0x43b410;
 loop { match pc {
 0x43b410 => {
  { let v: u8 = cpu.r8(0x509e30u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x509e32u32, v); }
  if cpu.zf { pc = 0x43b48b; continue; }
  pc = 0x43b422; continue;
 }
 0x43b422 => {
  { let v: u32 = 0x5u32; cpu.esi = v; }
  pc = 0x43b427; continue;
 }
 0x43b427 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x509e20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x43b46f; continue; }
  pc = 0x43b436; continue;
 }
 0x43b436 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x509f68u32.wrapping_add(cpu.eax.wrapping_mul(8))), cpu.esi); }
  if cpu.zf { pc = 0x43b46f; continue; }
  pc = 0x43b442; continue;
 }
 0x43b442 => {
  cpu.push(0x43b447); f_0043b1f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43b484; continue; }
  pc = 0x43b44b; continue;
 }
 0x43b44b => {
  cpu.push(0x43b450); f_0043b280(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x43b484; continue; }
  pc = 0x43b454; continue;
 }
 0x43b454 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x509e32u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43b462); f_00477bf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b484; continue; }
  pc = 0x43b469; continue;
 }
 0x43b469 => {
  { let v: u8 = cpu.r8(0x509e32u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x43b46f; continue;
 }
 0x43b46f => {
  { let v: u8 = cpu.r8(0x509e30u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.eax as u8)); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x509e32u32, v); }
  if !cpu.zf { cpu.poll(); pc = 0x43b427; continue; }
  pc = 0x43b480; continue;
 }
 0x43b480 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b484 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b48b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b490); }
 let mut pc: u32 = 0x43b490;
 loop { match pc {
 0x43b490 => {
  { let v: u8 = cpu.r8(0x509e32u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x43b4a2; continue; }
  pc = 0x43b49c; continue;
 }
 0x43b49c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b4a2 => {
  cpu.push(0x43b4a7); f_0043b2c0(cpu);
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x43b4b3); f_0043b310(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x43b51f; continue; }
  pc = 0x43b4b8; continue;
 }
 0x43b4b8 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x509e20u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0x509f68u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ebx = v; }
  pc = 0x43b4c9; continue;
 }
 0x43b4c9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x28u32); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43b4fb; continue; }
  pc = 0x43b4d7; continue;
 }
 0x43b4d7 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0x5u32); }
  if cpu.zf { pc = 0x43b4fb; continue; }
  pc = 0x43b4dc; continue;
 }
 0x43b4dc => {
  cpu.push(0x43b4e1); f_0043b1f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43b516; continue; }
  pc = 0x43b4e5; continue;
 }
 0x43b4e5 => {
  cpu.push(0x43b4ea); f_0043b280(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x43b516; continue; }
  pc = 0x43b4ee; continue;
 }
 0x43b4ee => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43b4f4); f_00477bf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b516; continue; }
  pc = 0x43b4fb; continue;
 }
 0x43b4fb => {
  cpu.push(0x43b500); f_0043b310(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43b4c9; continue; }
  pc = 0x43b505; continue;
 }
 0x43b505 => {
  { let v: u32 = cpu.r32(0x509f08u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b516 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b51f => {
  { let v: u32 = cpu.r32(0x509f08u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b530); }
 let mut pc: u32 = 0x43b530;
 loop { match pc {
 0x43b530 => {
  { let v: u8 = cpu.r8(0x509e32u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x43b5ae; continue; }
  pc = 0x43b53c; continue;
 }
 0x43b53c => {
  cpu.push(0x43b541); f_0043b2c0(cpu);
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x43b54d); f_0043b310(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x43b5ae; continue; }
  pc = 0x43b552; continue;
 }
 0x43b552 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x509e20u32.wrapping_add(cpu.edi.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = 0x509f68u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ebx = v; }
  pc = 0x43b563; continue;
 }
 0x43b563 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x28u32); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43b595; continue; }
  pc = 0x43b571; continue;
 }
 0x43b571 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0x5u32); }
  if cpu.zf { pc = 0x43b595; continue; }
  pc = 0x43b576; continue;
 }
 0x43b576 => {
  cpu.push(0x43b57b); f_0043b1f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43b5a5; continue; }
  pc = 0x43b57f; continue;
 }
 0x43b57f => {
  cpu.push(0x43b584); f_0043b280(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x43b5a5; continue; }
  pc = 0x43b588; continue;
 }
 0x43b588 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43b58e); f_00477bf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b5a5; continue; }
  pc = 0x43b595; continue;
 }
 0x43b595 => {
  cpu.push(0x43b59a); f_0043b310(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43b563; continue; }
  pc = 0x43b59f; continue;
 }
 0x43b59f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b5a5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b5ae => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b5c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b5c0); }
 let mut pc: u32 = 0x43b5c0;
 loop { match pc {
 0x43b5c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b5ee; continue; }
  pc = 0x43b5c8; continue;
 }
 0x43b5c8 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43b5ee; continue; }
  pc = 0x43b5cd; continue;
 }
 0x43b5cd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v = 0x14u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x509e33u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x52561cu32); cpu.push(0x43b5e5); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b5ee => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b600); }
 let mut pc: u32 = 0x43b600;
 loop { match pc {
 0x43b600 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b63f; continue; }
  pc = 0x43b60a; continue;
 }
 0x43b60a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x43b623; continue; }
  pc = 0x43b60e; continue;
 }
 0x43b60e => {
  cpu.push(0x43b613); f_0043b310(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43b623; continue; }
  pc = 0x43b617; continue;
 }
 0x43b617 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x509e33u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b623 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x56bu32; cpu.push(v); }
  { let v = 0x4c41d8u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43b63c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43b63f; continue;
 }
 0x43b63f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b650); }
 let mut pc: u32 = 0x43b650;
 loop { match pc {
 0x43b650 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b68f; continue; }
  pc = 0x43b65a; continue;
 }
 0x43b65a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x43b673; continue; }
  pc = 0x43b65e; continue;
 }
 0x43b65e => {
  cpu.push(0x43b663); f_0043b310(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43b673; continue; }
  pc = 0x43b667; continue;
 }
 0x43b667 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x509e83u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b673 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x590u32; cpu.push(v); }
  { let v = 0x4c41d8u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43b68c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43b68f; continue;
 }
 0x43b68f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b6a0); }
 let mut pc: u32 = 0x43b6a0;
 loop { match pc {
 0x43b6a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b6be; continue; }
  pc = 0x43b6a8; continue;
 }
 0x43b6a8 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43b6be; continue; }
  pc = 0x43b6ad; continue;
 }
 0x43b6ad => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509e20u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b6be => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x5b0u32; cpu.push(v); }
  { let v = 0x4c4310u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43b6d7); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b6e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b6e0); }
 let mut pc: u32 = 0x43b6e0;
 loop { match pc {
 0x43b6e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b6f5; continue; }
  pc = 0x43b6e8; continue;
 }
 0x43b6e8 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43b6f5; continue; }
  pc = 0x43b6ed; continue;
 }
 0x43b6ed => {
  { let v: u32 = cpu.r32(0x509e20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b6f5 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b700); }
 let mut pc: u32 = 0x43b700;
 loop { match pc {
 0x43b700 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x43b70b); f_0043b310(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43b729; continue; }
  pc = 0x43b70f; continue;
 }
 0x43b70f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x509e20u32; cpu.edi = v; }
  pc = 0x43b715; continue;
 }
 0x43b715 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x43b71b; continue; }
  pc = 0x43b71a; continue;
 }
 0x43b71a => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x43b71b; continue;
 }
 0x43b71b => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  cpu.push(0x43b724); f_0043b310(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43b715; continue; }
  pc = 0x43b728; continue;
 }
 0x43b728 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x43b729; continue;
 }
 0x43b729 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b730); }
 let mut pc: u32 = 0x43b730;
 loop { match pc {
 0x43b730 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509ee8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b740); }
 let mut pc: u32 = 0x43b740;
 loop { match pc {
 0x43b740 => {
  { let v: u32 = cpu.r32(0x509ee8u32); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b750); }
 let mut pc: u32 = 0x43b750;
 loop { match pc {
 0x43b750 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509ee9u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b760); }
 let mut pc: u32 = 0x43b760;
 loop { match pc {
 0x43b760 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x509ee9u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b770); }
 let mut pc: u32 = 0x43b770;
 loop { match pc {
 0x43b770 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x509f50u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x43b77e; continue;
 }
 0x43b77e => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x28u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x509ff0u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43b77e; continue; }
  pc = 0x43b799; continue;
 }
 0x43b799 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x509e1du32, v); }
  cpu.push(0x43b7a7); f_0043b180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x43b7b2); f_0043b180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.push(0x43b7ba); f_0043b700(cpu);
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43b7fa; continue; }
  pc = 0x43b7be; continue;
 }
 0x43b7be => {
  cpu.push(0x43b7c3); f_0043b1f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b803; continue; }
  pc = 0x43b7c7; continue;
 }
 0x43b7c7 => {
  cpu.push(0x43b7cc); f_0043b700(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43b7d2); f_0045f830(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b7f0; continue; }
  pc = 0x43b7d9; continue;
 }
 0x43b7d9 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x67du32; cpu.push(v); }
  { let v = 0x4c4324u32; cpu.push(v); }
  cpu.push(0x43b7ed); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x43b7f0; continue;
 }
 0x43b7f0 => {
  cpu.push(0x43b7f5); f_00432030(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b7fa => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43b800); f_0043b1d0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x43b803; continue;
 }
 0x43b803 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b810); }
 let mut pc: u32 = 0x43b810;
 loop { match pc {
 0x43b810 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b832; continue; }
  pc = 0x43b818; continue;
 }
 0x43b818 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x6a7u32; cpu.push(v); }
  { let v = 0x4c4340u32; cpu.push(v); }
  cpu.push(0x43b82c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b832 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509f48u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x509f48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x509f4cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b860); }
 let mut pc: u32 = 0x43b860;
 loop { match pc {
 0x43b860 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43b882; continue; }
  pc = 0x43b868; continue;
 }
 0x43b868 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x6cbu32; cpu.push(v); }
  { let v = 0x4c4340u32; cpu.push(v); }
  cpu.push(0x43b87c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b882 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x4cu32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1eu8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43b8c5; continue; }
  pc = 0x43b88e; continue;
 }
 0x43b88e => {
  { cpu.sub8((cpu.eax as u8), 0x18u8); }
  if cpu.zf { pc = 0x43b8c5; continue; }
  pc = 0x43b892; continue;
 }
 0x43b892 => {
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b8c5; continue; }
  pc = 0x43b897; continue;
 }
 0x43b897 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509f58u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x509f58u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x509f5cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x509f5cu32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x509efcu32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509efcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x43b8c5; continue;
 }
 0x43b8c5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b8d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b8d0); }
 let mut pc: u32 = 0x43b8d0;
 loop { match pc {
 0x43b8d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x43b8f2; continue; }
  pc = 0x43b8d8; continue;
 }
 0x43b8d8 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x6fbu32; cpu.push(v); }
  { let v = 0x4c4340u32; cpu.push(v); }
  cpu.push(0x43b8ec); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b8f2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x4cu32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x1eu8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43b929; continue; }
  pc = 0x43b8ff; continue;
 }
 0x43b8ff => {
  { cpu.sub8((cpu.ecx as u8), 0x18u8); }
  if cpu.zf { pc = 0x43b929; continue; }
  pc = 0x43b904; continue;
 }
 0x43b904 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x43b929; continue; }
  pc = 0x43b909; continue;
 }
 0x43b909 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509f50u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x509f50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x509f54u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f54u32.wrapping_add(cpu.eax), v); }
  pc = 0x43b929; continue;
 }
 0x43b929 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b930); }
 let mut pc: u32 = 0x43b930;
 loop { match pc {
 0x43b930 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b953; continue; }
  pc = 0x43b938; continue;
 }
 0x43b938 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43b953; continue; }
  pc = 0x43b93d; continue;
 }
 0x43b93d => {
  { let v: u32 = cpu.r32(0x509e20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43b953; continue; }
  pc = 0x43b948; continue;
 }
 0x43b948 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509f68u32.wrapping_add(cpu.eax.wrapping_mul(8))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b953 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b960); }
 let mut pc: u32 = 0x43b960;
 loop { match pc {
 0x43b960 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43b98c; continue; }
  pc = 0x43b968; continue;
 }
 0x43b968 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43b98c; continue; }
  pc = 0x43b96d; continue;
 }
 0x43b96d => {
  { let v: u32 = cpu.r32(0x509e20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43b98c; continue; }
  pc = 0x43b978; continue;
 }
 0x43b978 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f68u32.wrapping_add(cpu.eax.wrapping_mul(8)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b98c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043b990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43b990); }
 let mut pc: u32 = 0x43b990;
 loop { match pc {
 0x43b990 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x43b9e0; continue; }
  pc = 0x43b99a; continue;
 }
 0x43b99a => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43b9e0; continue; }
  pc = 0x43b99f; continue;
 }
 0x43b99f => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f54u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f58u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f5cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f60u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f64u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x509f68u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43b9e0 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x777u32; cpu.push(v); }
  { let v = 0x4c4310u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43b9f9); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ba00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ba00); }
 let mut pc: u32 = 0x43ba00;
 loop { match pc {
 0x43ba00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x509f48u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ba10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ba10); }
 let mut pc: u32 = 0x43ba10;
 loop { match pc {
 0x43ba10 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  cpu.push(0x43ba1c); f_0043b310(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43bbac; continue; }
  pc = 0x43ba24; continue;
 }
 0x43ba24 => {
  { let v: u32 = 0x509eecu32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x509f50u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x43ba35; continue;
 }
 0x43ba35 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffff34u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43bb60; continue; }
  pc = 0x43ba47; continue;
 }
 0x43ba47 => {
  cpu.push(0x43ba4c); f_0043b740(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x43bb87; continue; }
  pc = 0x43ba54; continue;
 }
 0x43ba54 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43bb87; continue; }
  pc = 0x43ba5d; continue;
 }
 0x43ba5d => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x43ba63); f_0043b930(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43ba93; continue; }
  pc = 0x43ba6c; continue;
 }
 0x43ba6c => {
  cpu.poll(); pc = cpu.r32(0x43bbb8u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x43ba73 => {
  { let v: u32 = 0xffffff9cu32; cpu.ebx = v; }
  pc = 0x43baaf; continue;
 }
 0x43ba7a => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x43baaf; continue;
 }
 0x43ba7e => {
  { let v: u32 = 0x64u32; cpu.ebx = v; }
  pc = 0x43baaf; continue;
 }
 0x43ba85 => {
  { let v: u32 = 0xc8u32; cpu.ebx = v; }
  pc = 0x43baaf; continue;
 }
 0x43ba8c => {
  { let v: u32 = 0x12cu32; cpu.ebx = v; }
  pc = 0x43baaf; continue;
 }
 0x43ba93 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x7cfu32; cpu.push(v); }
  { let v = 0x4c436cu32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43baac); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43baaf; continue;
 }
 0x43baaf => {
  cpu.push(0x43bab4); f_0043b1f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43baba; continue; }
  pc = 0x43bab8; continue;
 }
 0x43bab8 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x43baba; continue;
 }
 0x43baba => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  cpu.push(0x43bac4); f_0043b740(cpu);
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x43baeb; continue; }
  pc = 0x43bac8; continue;
 }
 0x43bac8 => {
  cpu.push(0x43bacd); f_00460450(cpu);
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  if cpu.zf { pc = 0x43bae6; continue; }
  pc = 0x43bad2; continue;
 }
 0x43bad2 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x43badf; continue; }
  pc = 0x43bad5; continue;
 }
 0x43bad5 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x43baeb; continue; }
  pc = 0x43bad8; continue;
 }
 0x43bad8 => {
  { let v: u32 = 0x3u32; cpu.esi = v; }
  pc = 0x43baeb; continue;
 }
 0x43badf => {
  { let v: u32 = 0x2u32; cpu.esi = v; }
  pc = 0x43baeb; continue;
 }
 0x43bae6 => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x43baeb; continue;
 }
 0x43baeb => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x43bb09); f_0043b740(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x43bb60; continue; }
  pc = 0x43bb0e; continue;
 }
 0x43bb0e => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x43bb14); f_0043b930(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x5u32); }
  if cpu.zf { pc = 0x43bb60; continue; }
  pc = 0x43bb1c; continue;
 }
 0x43bb1c => {
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x43bb23); f_0043b160(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43bb3a; continue; }
  pc = 0x43bb2a; continue;
 }
 0x43bb2a => {
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x43bb31); f_0043b160(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x43bb3a; continue;
 }
 0x43bb3a => {
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x43bb41); f_0043b160(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43bb60; continue; }
  pc = 0x43bb48; continue;
 }
 0x43bb48 => {
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x43bb4f); f_0043b160(cpu);
  { let v: u8 = cpu.r8(0x509efcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add((cpu.eax as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x509efcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x43bb60; continue;
 }
 0x43bb60 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x28u32); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43bb74); f_0043b310(cpu);
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43ba35; continue; }
  pc = 0x43bb7c; continue;
 }
 0x43bb7c => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43bb87 => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x81au32; cpu.push(v); }
  { let v = 0x4c4358u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43bba0); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43bbac => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bbd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bbd0); }
 let mut pc: u32 = 0x43bbd0;
 loop { match pc {
 0x43bbd0 => {
  { let v: u32 = cpu.r32(0x509f60u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509f64u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x509f4cu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x509f54u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f64u32, v); }
  { let v: u32 = cpu.r32(0x509f48u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x509f5cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x509f4cu32, v); }
  { let v: u32 = cpu.r32(0x509f50u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509f54u32, v); }
  { let v: u32 = cpu.r32(0x509f58u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x509efcu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509f5cu32, v); }
  { let v: u8 = cpu.r8(0x509f58u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.sub8((cpu.eax as u8), (cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509efcu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bc30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bc30); }
 let mut pc: u32 = 0x43bc30;
 loop { match pc {
 0x43bc30 => {
  cpu.push(0x43bc35); f_0043bcc0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x522ed0u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = 0x2d0u32; cpu.push(v); }
  { let v = 0x509d18u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x509eeau32, v); }
  cpu.push(0x43bc53); f_00438bf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43bc74; continue; }
  pc = 0x43bc5a; continue;
 }
 0x43bc5a => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x856u32; cpu.push(v); }
  { let v = 0x4bfcd8u32; cpu.push(v); }
  cpu.push(0x43bc6e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43bc74 => {
  cpu.push(0x43bc79); f_0043bcc0(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bc80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bc80); }
 let mut pc: u32 = 0x43bc80;
 loop { match pc {
 0x43bc80 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x2d0u32; cpu.push(v); }
  { let v = 0x509d18u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43bc94); f_00438bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43bcb5; continue; }
  pc = 0x43bc9b; continue;
 }
 0x43bc9b => {
  { let v = 0x4c42a8u32; cpu.push(v); }
  { let v = 0x86fu32; cpu.push(v); }
  { let v = 0x4c0510u32; cpu.push(v); }
  cpu.push(0x43bcaf); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43bcb5 => {
  cpu.push(0x43bcba); f_0043bcc0(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bcc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bcc0); }
 let mut pc: u32 = 0x43bcc0;
 loop { match pc {
 0x43bcc0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x509e83u32; cpu.edi = v; }
  pc = 0x43bcc8; continue;
 }
 0x43bcc8 => {
  { let v: u32 = 0x4c208cu32; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x43bccf; continue;
 }
 0x43bccf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43bcf7; continue; }
  pc = 0x43bcd9; continue;
 }
 0x43bcd9 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x43bcf3; continue; }
  pc = 0x43bcdd; continue;
 }
 0x43bcdd => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43bcf7; continue; }
  pc = 0x43bce9; continue;
 }
 0x43bce9 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x43bccf; continue; }
  pc = 0x43bcf3; continue;
 }
 0x43bcf3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43bcfc; continue;
 }
 0x43bcf7 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x43bcfc; continue;
 }
 0x43bcfc => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43bd11; continue; }
  pc = 0x43bd00; continue;
 }
 0x43bd00 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43bd02; continue;
 }
 0x43bd02 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = !(cpu.ecx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { cpu.sub32(cpu.eax, 0x19u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43bd02; continue; }
  pc = 0x43bd11; continue;
 }
 0x43bd11 => {
  { let v: u32 = cpu.edi.wrapping_add(0x19u32); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x509ee7u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43bcc8; continue; }
  pc = 0x43bd1c; continue;
 }
 0x43bd1c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bd20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bd20); }
 let mut pc: u32 = 0x43bd20;
 loop { match pc {
 0x43bd20 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xb4u32; cpu.ecx = v; }
  { let v: u32 = 0x509d18u32; cpu.esi = v; }
  { let v: u32 = 0x509a48u32; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bd40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bd40); }
 let mut pc: u32 = 0x43bd40;
 loop { match pc {
 0x43bd40 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xb4u32; cpu.ecx = v; }
  { let v: u32 = 0x509a48u32; cpu.esi = v; }
  { let v: u32 = 0x509d18u32; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bd60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bd60); }
 let mut pc: u32 = 0x43bd60;
 loop { match pc {
 0x43bd60 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43bd69); f_0043b310(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x43bd75); f_0043ba00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x43bd82); f_0043b310(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43bdc2; continue; }
  pc = 0x43bd86; continue;
 }
 0x43bd86 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43bd8c); f_0043b6e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43bdb7; continue; }
  pc = 0x43bd93; continue;
 }
 0x43bd93 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43bd99); f_0043ba00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43bdb7; continue; }
  pc = 0x43bda3; continue;
 }
 0x43bda3 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43bda9); f_0043ba00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if !cpu.zf { pc = 0x43bdb8; continue; }
  pc = 0x43bdb3; continue;
 }
 0x43bdb3 => {
  { cpu.sub32(cpu.ebp, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43bdb8; continue; }
  pc = 0x43bdb7; continue;
 }
 0x43bdb7 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  pc = 0x43bdb8; continue;
 }
 0x43bdb8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  cpu.push(0x43bdbe); f_0043b310(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43bd86; continue; }
  pc = 0x43bdc2; continue;
 }
 0x43bdc2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bdd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bdd0); }
 let mut pc: u32 = 0x43bdd0;
 loop { match pc {
 0x43bdd0 => {
  { let v: u32 = cpu.r32(0x509fe8u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x509ff0u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bde0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bde0); }
 let mut pc: u32 = 0x43bde0;
 loop { match pc {
 0x43bde0 => {
  { let v: u32 = cpu.r32(0x509fe8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509fecu32); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043be00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43be00); }
 let mut pc: u32 = 0x43be00;
 loop { match pc {
 0x43be00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x509fe8u32, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c11ccu32; cpu.push(v); }
  { let v = 0x509ff0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x509fecu32, v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x43be24); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043be30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43be30); }
 let mut pc: u32 = 0x43be30;
 loop { match pc {
 0x43be30 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509fe8u32, v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509fecu32, v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x509ff0u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043be70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43be70); }
 let mut pc: u32 = 0x43be70;
 loop { match pc {
 0x43be70 => {
  { let v: u32 = cpu.r32(0x509fe8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043be80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43be80); }
 let mut pc: u32 = 0x43be80;
 loop { match pc {
 0x43be80 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x108u32); cpu.esp = v; }
  { let v = 0x509d18u32; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x43be92); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4c18e0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x43bea6); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43beb3); f_00438980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bed0); }
 let mut pc: u32 = 0x43bed0;
 loop { match pc {
 0x43bed0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509a40u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bee0); }
 let mut pc: u32 = 0x43bee0;
 loop { match pc {
 0x43bee0 => {
  { let v: u32 = cpu.r32(0x509a40u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bef0); }
 let mut pc: u32 = 0x43bef0;
 loop { match pc {
 0x43bef0 => {
  { let v: u8 = cpu.r8(0x509eeau32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bf00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bf00); }
 let mut pc: u32 = 0x43bf00;
 loop { match pc {
 0x43bf00 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x509d18u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043bf30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43bf30); }
 let mut pc: u32 = 0x43bf30;
 loop { match pc {
 0x43bf30 => {
  { let v = 0x60u32; cpu.push(v); }
  cpu.push(0x43bf37); f_00460440(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x4c1ac0u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x43bf46); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b2a0u32; cpu.push(v); }
  cpu.push(0x43bf54); f_00436b60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43bf75; continue; }
  pc = 0x43bf5b; continue;
 }
 0x43bf5b => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x92u32; cpu.push(v); }
  { let v = 0x4c11f0u32; cpu.push(v); }
  cpu.push(0x43bf6f); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43bf75 => {
  { let v = 0x60u32; cpu.push(v); }
  cpu.push(0x43bf7c); f_00460440(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x4c1ab4u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x43bf8b); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b2a4u32; cpu.push(v); }
  cpu.push(0x43bf99); f_00436b60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43bfba; continue; }
  pc = 0x43bfa0; continue;
 }
 0x43bfa0 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x98u32; cpu.push(v); }
  { let v = 0x4c11f0u32; cpu.push(v); }
  cpu.push(0x43bfb4); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43bfba => {
  { let v = 0x60u32; cpu.push(v); }
  cpu.push(0x43bfc1); f_00460440(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x4c4404u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x43bfd0); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b2a8u32; cpu.push(v); }
  cpu.push(0x43bfde); f_00436b60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43bfff; continue; }
  pc = 0x43bfe5; continue;
 }
 0x43bfe5 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x9eu32; cpu.push(v); }
  { let v = 0x4c11f0u32; cpu.push(v); }
  cpu.push(0x43bff9); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43bfff => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43c008); f_0043d610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c029; continue; }
  pc = 0x43c00f; continue;
 }
 0x43c00f => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xaau32; cpu.push(v); }
  { let v = 0x4c43f0u32; cpu.push(v); }
  cpu.push(0x43c023); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c029 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x43c032); f_0043d610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c053; continue; }
  pc = 0x43c039; continue;
 }
 0x43c039 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xb2u32; cpu.push(v); }
  { let v = 0x4c43f0u32; cpu.push(v); }
  cpu.push(0x43c04d); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c053 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43c05a); f_00439e20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b26cu32, v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x43c069); f_00439e20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b270u32, v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xfu32; cpu.push(v); }
  { let v = 0x4c43e4u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x43c083); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b274u32; cpu.push(v); }
  cpu.push(0x43c091); f_00439440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c0b2; continue; }
  pc = 0x43c098; continue;
 }
 0x43c098 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xd2u32; cpu.push(v); }
  { let v = 0x4c41bcu32; cpu.push(v); }
  cpu.push(0x43c0ac); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c0b2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xfu32; cpu.push(v); }
  { let v = 0x4c43d8u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x43c0c4); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b278u32; cpu.push(v); }
  cpu.push(0x43c0d2); f_00439440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c0f3; continue; }
  pc = 0x43c0d9; continue;
 }
 0x43c0d9 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xdau32; cpu.push(v); }
  { let v = 0x4c41bcu32; cpu.push(v); }
  cpu.push(0x43c0ed); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c0f3 => {
  { let v = 0x4c43bcu32; cpu.push(v); }
  { let v = 0x4b000u32; cpu.push(v); }
  { let v = 0x50aa50u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50b294u32, v); }
  cpu.push(0x43c111); f_0044af30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c132; continue; }
  pc = 0x43c118; continue;
 }
 0x43c118 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xeau32; cpu.push(v); }
  { let v = 0x4bf090u32; cpu.push(v); }
  cpu.push(0x43c12c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c132 => {
  { let v: u32 = cpu.r32(0x50aa50u32); cpu.eax = v; }
  { let v = 0x280u32; cpu.push(v); }
  { let v = 0x1e0u32; cpu.push(v); }
  { let v = 0x280u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c14c); f_0044b110(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43c159); f_0043ca50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c177; continue; }
  pc = 0x43c160; continue;
 }
 0x43c160 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xf4u32; cpu.push(v); }
  { let v = 0x4c43a8u32; cpu.push(v); }
  cpu.push(0x43c174); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c177; continue;
 }
 0x43c177 => {
  cpu.push(0x43c17c); f_00461e70(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b28cu32; cpu.push(v); }
  { let v = 0x50aa64u32; cpu.push(v); }
  cpu.push(0x43c18c); f_00463a60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0xffu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x50ae68u32; cpu.push(v); }
  { let v = 0x4c439cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43c1a7); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c1b0); f_0042b5f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c1ce; continue; }
  pc = 0x43c1b7; continue;
 }
 0x43c1b7 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x100u32; cpu.push(v); }
  { let v = 0x4c176cu32; cpu.push(v); }
  cpu.push(0x43c1cb); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c1ce; continue;
 }
 0x43c1ce => {
  cpu.push(0x43c1d3); f_00461e70(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b290u32; cpu.push(v); }
  { let v = 0x50ae68u32; cpu.push(v); }
  cpu.push(0x43c1e3); f_00463a60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x280u32; cpu.w32(0x50aa58u32, v); }
  { let v: u32 = 0x1e0u32; cpu.w32(0x50aa5cu32, v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43c201); f_00461e90(cpu);
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x50aa58u32)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50aa60u32, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x50aa5cu32)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x4c4384u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50aa54u32; cpu.push(v); }
  cpu.push(0x43c227); f_0044af30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c248; continue; }
  pc = 0x43c22e; continue;
 }
 0x43c22e => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x113u32; cpu.push(v); }
  { let v = 0x4bf090u32; cpu.push(v); }
  cpu.push(0x43c242); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c248 => {
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50aa5cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50aa58u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c268); f_0044b110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.push(0x43c270); f_0043cbf0(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c040); }
 let mut pc: u32 = 0x43c040;
 loop { match pc {
 0x43c040 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffff0u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.ecx >> 8) as u8)); cpu.w8(0xfffffff0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x7du8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c280); }
 let mut pc: u32 = 0x43c280;
 loop { match pc {
 0x43c280 => {
  { let v: u32 = cpu.r32(0x50b2a0u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c28b); f_004370d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c2a9; continue; }
  pc = 0x43c292; continue;
 }
 0x43c292 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x132u32; cpu.push(v); }
  { let v = 0x4c0d1cu32; cpu.push(v); }
  cpu.push(0x43c2a6); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c2a9; continue;
 }
 0x43c2a9 => {
  { let v: u32 = cpu.r32(0x50b2a4u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43c2b5); f_004370d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c2d3; continue; }
  pc = 0x43c2bc; continue;
 }
 0x43c2bc => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x134u32; cpu.push(v); }
  { let v = 0x4c0d1cu32; cpu.push(v); }
  cpu.push(0x43c2d0); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c2d3; continue;
 }
 0x43c2d3 => {
  { let v: u32 = cpu.r32(0x50b2a8u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c2df); f_004370d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c2fd; continue; }
  pc = 0x43c2e6; continue;
 }
 0x43c2e6 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x136u32; cpu.push(v); }
  { let v = 0x4c0d1cu32; cpu.push(v); }
  cpu.push(0x43c2fa); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c2fd; continue;
 }
 0x43c2fd => {
  { let v: u32 = cpu.r32(0x50b28cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c308); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c326; continue; }
  pc = 0x43c30f; continue;
 }
 0x43c30f => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x13cu32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43c323); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c326; continue;
 }
 0x43c326 => {
  { let v: u32 = cpu.r32(0x50b290u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43c332); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c350; continue; }
  pc = 0x43c339; continue;
 }
 0x43c339 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x13eu32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43c34d); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c350; continue;
 }
 0x43c350 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43c357); f_0043d680(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c375; continue; }
  pc = 0x43c35e; continue;
 }
 0x43c35e => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x144u32; cpu.push(v); }
  { let v = 0x4c4458u32; cpu.push(v); }
  cpu.push(0x43c372); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c375; continue;
 }
 0x43c375 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x43c37c); f_0043d680(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c39a; continue; }
  pc = 0x43c383; continue;
 }
 0x43c383 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x146u32; cpu.push(v); }
  { let v = 0x4c4458u32; cpu.push(v); }
  cpu.push(0x43c397); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c39a; continue;
 }
 0x43c39a => {
  { let v: u32 = cpu.r32(0x50aa50u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c3a6); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c3c4; continue; }
  pc = 0x43c3ad; continue;
 }
 0x43c3ad => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x14eu32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43c3c1); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c3c4; continue;
 }
 0x43c3c4 => {
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c3cf); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c3ed; continue; }
  pc = 0x43c3d6; continue;
 }
 0x43c3d6 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x152u32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43c3ea); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c3ed; continue;
 }
 0x43c3ed => {
  { let v: u32 = cpu.r32(0x50b274u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43c3f9); f_00439550(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c417; continue; }
  pc = 0x43c400; continue;
 }
 0x43c400 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x158u32; cpu.push(v); }
  { let v = 0x4c4448u32; cpu.push(v); }
  cpu.push(0x43c414); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c417; continue;
 }
 0x43c417 => {
  { let v: u32 = cpu.r32(0x50b278u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c423); f_00439550(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c441; continue; }
  pc = 0x43c42a; continue;
 }
 0x43c42a => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x15au32; cpu.push(v); }
  { let v = 0x4c4448u32; cpu.push(v); }
  cpu.push(0x43c43e); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x43c441; continue;
 }
 0x43c441 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c450); }
 let mut pc: u32 = 0x43c450;
 loop { match pc {
 0x43c450 => {
  cpu.push(0x43c455); f_0043a830(cpu);
  cpu.push(0x43c45a); f_0043aad0(cpu);
  cpu.push(0x43c45f); f_0043c6c0(cpu);
  cpu.push(0x43c464); f_0043e010(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50aa48u32; cpu.push(v); }
  cpu.push(0x43c473); f_0043f540(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c494; continue; }
  pc = 0x43c47a; continue;
 }
 0x43c47a => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x18fu32; cpu.push(v); }
  { let v = 0x4c18d4u32; cpu.push(v); }
  cpu.push(0x43c48e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c494 => {
  { let v: u32 = cpu.r32(0x50aa48u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43c4a0); f_0043f6e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c4c1; continue; }
  pc = 0x43c4a7; continue;
 }
 0x43c4a7 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x199u32; cpu.push(v); }
  { let v = 0x4c18ccu32; cpu.push(v); }
  cpu.push(0x43c4bb); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c4c1 => {
  { let v: u32 = cpu.r32(0x50aa48u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c4cd); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c4ee; continue; }
  pc = 0x43c4d4; continue;
 }
 0x43c4d4 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x1a3u32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43c4e8); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c4ee => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c500); }
 let mut pc: u32 = 0x43c500;
 loop { match pc {
 0x43c500 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b290u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c51c); f_00447bb0(cpu);
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c54d); f_0043a8b0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43c626; continue; }
  pc = 0x43c55e; continue;
 }
 0x43c55e => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x43c626; continue; }
  pc = 0x43c567; continue;
 }
 0x43c567 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x4fa524u32; cpu.esi = v; }
  cpu.push(0x43c572); f_0043ab70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43c575; continue;
 }
 0x43c575 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43c59d; continue; }
  pc = 0x43c57f; continue;
 }
 0x43c57f => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x43c599; continue; }
  pc = 0x43c583; continue;
 }
 0x43c583 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43c59d; continue; }
  pc = 0x43c58f; continue;
 }
 0x43c58f => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x43c575; continue; }
  pc = 0x43c599; continue;
 }
 0x43c599 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43c5a2; continue;
 }
 0x43c59d => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x43c5a2; continue;
 }
 0x43c5a2 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c5b4; continue; }
  pc = 0x43c5a6; continue;
 }
 0x43c5a6 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43c5ac); f_0043ab90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if cpu.zf { pc = 0x43c626; continue; }
  pc = 0x43c5b4; continue;
 }
 0x43c5b4 => {
  cpu.push(0x43c5b9); f_0045ef10(cpu);
  { let v: u32 = 0x140u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  cpu.push(0x43c5c5); f_00460490(cpu);
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x50b2a0u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x43c5dc); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c5fa; continue; }
  pc = 0x43c5e3; continue;
 }
 0x43c5e3 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x1c7u32; cpu.push(v); }
  { let v = 0x4c3c3cu32; cpu.push(v); }
  cpu.push(0x43c5f7); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43c5fa; continue;
 }
 0x43c5fa => {
  { let v: u32 = cpu.r32(0x50b2a0u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c608); f_00436ef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c626; continue; }
  pc = 0x43c60f; continue;
 }
 0x43c60f => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x1c8u32; cpu.push(v); }
  { let v = 0x4c446cu32; cpu.push(v); }
  cpu.push(0x43c623); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x43c626; continue;
 }
 0x43c626 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c630); }
 let mut pc: u32 = 0x43c630;
 loop { match pc {
 0x43c630 => {
  { let v: u32 = cpu.r32(0x50b28cu32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c648); f_00447bb0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c650); }
 let mut pc: u32 = 0x43c650;
 loop { match pc {
 0x43c650 => {
  cpu.push(0x43c655); f_0043cbf0(cpu);
  { let v: u32 = cpu.r32(0x50b294u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43c660; continue; }
  pc = 0x43c65e; continue;
 }
 0x43c65e => {
  let t = cpu.eax; cpu.push(0x43c660); cpu.call(t);
  pc = 0x43c660; continue;
 }
 0x43c660 => {
  { let v: u32 = cpu.r32(0x50b290u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c678); f_00447bb0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.push(0x43c680); f_0043ca20(cpu);
  cpu.push(0x43c685); f_0043d4f0(cpu);
  cpu.push(0x43c68a); f_0043dfb0(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c690); }
 let mut pc: u32 = 0x43c690;
 loop { match pc {
 0x43c690 => {
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c6a0); }
 let mut pc: u32 = 0x43c6a0;
 loop { match pc {
 0x43c6a0 => {
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c6c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c6c0); }
 let mut pc: u32 = 0x43c6c0;
 loop { match pc {
 0x43c6c0 => {
  { let v: u32 = 0x50a008u32; cpu.eax = v; }
  pc = 0x43c6c5; continue;
 }
 0x43c6c5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x50a440u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43c6c5; continue; }
  pc = 0x43c6d5; continue;
 }
 0x43c6d5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c6e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c6e0); }
 let mut pc: u32 = 0x43c6e0;
 loop { match pc {
 0x43c6e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43c6fd; continue; }
  pc = 0x43c6e8; continue;
 }
 0x43c6e8 => {
  { cpu.sub32(cpu.eax, 0x1eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43c6fd; continue; }
  pc = 0x43c6ed; continue;
 }
 0x43c6ed => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50a008u32.wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c6fd => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x262u32; cpu.push(v); }
  { let v = 0x4c4480u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43c716); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c720); }
 let mut pc: u32 = 0x43c720;
 loop { match pc {
 0x43c720 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43c741; continue; }
  pc = 0x43c728; continue;
 }
 0x43c728 => {
  { cpu.sub32(cpu.eax, 0x1eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43c741; continue; }
  pc = 0x43c72d; continue;
 }
 0x43c72d => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x50a008u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c741 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x279u32; cpu.push(v); }
  { let v = 0x4c4480u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43c75a); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c760); }
 let mut pc: u32 = 0x43c760;
 loop { match pc {
 0x43c760 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43c781; continue; }
  pc = 0x43c768; continue;
 }
 0x43c768 => {
  { cpu.sub32(cpu.eax, 0x1eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43c781; continue; }
  pc = 0x43c76d; continue;
 }
 0x43c76d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50a010u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c781 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x291u32; cpu.push(v); }
  { let v = 0x4c4480u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43c79a); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c7a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c7a0); }
 let mut pc: u32 = 0x43c7a0;
 loop { match pc {
 0x43c7a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x509ff8u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x509ffcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50a004u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50a000u32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c7d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c7d0); }
 let mut pc: u32 = 0x43c7d0;
 loop { match pc {
 0x43c7d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x50a008u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43c805; continue; }
  pc = 0x43c7e5; continue;
 }
 0x43c7e5 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x2cdu32; cpu.push(v); }
  { let v = 0x4c4494u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43c7fe); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c805 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x50a008u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50a014u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50a018u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50a00cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50a010u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50a01cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x43c84b); f_0043e680(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x50a020u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c85f); f_0043e680(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x50a022u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43c873); f_0043e680(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x50a024u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c887); f_0043e680(cpu);
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x50a026u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50a028u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c8b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c8b0); }
 let mut pc: u32 = 0x43c8b0;
 loop { match pc {
 0x43c8b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x50a008u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c8e5; continue; }
  pc = 0x43c8c5; continue;
 }
 0x43c8c5 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x300u32; cpu.push(v); }
  { let v = 0x4c44a4u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43c8de); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c8e5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c8ef); f_0043e680(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x50a020u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43c903); f_0043e680(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x50a022u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c917); f_0043e680(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x50a024u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c92b); f_0043e680(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x50a026u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043c940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43c940); }
 let mut pc: u32 = 0x43c940;
 loop { match pc {
 0x43c940 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x50a008u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43c959; continue; }
  pc = 0x43c955; continue;
 }
 0x43c955 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43c959 => {
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50a014u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x509ff8u32); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50a018u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50a00cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43c9a2); f_00439be0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1e0u32; cpu.push(v); }
  { let v = 0x280u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43c9b8); f_00447b20(cpu);
  { let v: u32 = cpu.r32(0x50a028u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x50a026u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x50a024u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = cpu.r16(0x50a022u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = cpu.r16(0x50a020u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50a01cu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50a010u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43c9f7); f_00470fe0(cpu);
  { let v: u32 = cpu.r32(0x50a00cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43ca0e); f_00439610(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ca20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ca20); }
 let mut pc: u32 = 0x43ca20;
 loop { match pc {
 0x43ca20 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0x50a008u32; cpu.esi = v; }
  pc = 0x43ca29; continue;
 }
 0x43ca29 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x43ca37; continue; }
  pc = 0x43ca2e; continue;
 }
 0x43ca2e => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43ca34); f_0043c940(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43ca37; continue;
 }
 0x43ca37 => {
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0x50a440u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43ca29; continue; }
  pc = 0x43ca43; continue;
 }
 0x43ca43 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ca50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ca50); }
 let mut pc: u32 = 0x43ca50;
 loop { match pc {
 0x43ca50 => {
  { let v: u32 = cpu.r32(0x50aa50u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43ca70); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43ca79); f_0042b800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43ca9b; continue; }
  pc = 0x43ca80; continue;
 }
 0x43ca80 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x3b3u32; cpu.push(v); }
  { let v = 0x4c1a00u32; cpu.push(v); }
  cpu.push(0x43ca94); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ca9b => {
  { let v = 0xffu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x50aa64u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43caaf); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43cab8); f_0042b5f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43cada; continue; }
  pc = 0x43cabf; continue;
 }
 0x43cabf => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x3bdu32; cpu.push(v); }
  { let v = 0x4c176cu32; cpu.push(v); }
  cpu.push(0x43cad3); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43cada => {
  { let v = 0x50aa64u32; cpu.push(v); }
  cpu.push(0x43cae4); f_00461c20(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043caf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43caf0); }
 let mut pc: u32 = 0x43caf0;
 loop { match pc {
 0x43caf0 => {
  { let v: u32 = cpu.r32(0x50aa50u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43cb10); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43cb19); f_0042b800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43cb3b; continue; }
  pc = 0x43cb20; continue;
 }
 0x43cb20 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x3e2u32; cpu.push(v); }
  { let v = 0x4c1a00u32; cpu.push(v); }
  cpu.push(0x43cb34); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43cb3b => {
  { let v = 0xffu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x50aa64u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43cb4f); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43cb58); f_0042b5f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43cb7a; continue; }
  pc = 0x43cb5f; continue;
 }
 0x43cb5f => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x3ecu32; cpu.push(v); }
  { let v = 0x4c176cu32; cpu.push(v); }
  cpu.push(0x43cb73); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43cb7a => {
  { let v = 0x50aa64u32; cpu.push(v); }
  cpu.push(0x43cb84); f_00461c20(cpu);
  { let v: u32 = cpu.r32(0x50b28cu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43cb93); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43cbb1; continue; }
  pc = 0x43cb9a; continue;
 }
 0x43cb9a => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x3fau32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43cbae); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43cbb1; continue;
 }
 0x43cbb1 => {
  cpu.push(0x43cbb6); f_00461e70(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b28cu32; cpu.push(v); }
  { let v = 0x50aa64u32; cpu.push(v); }
  cpu.push(0x43cbc6); f_00463a60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43cbe4; continue; }
  pc = 0x43cbcd; continue;
 }
 0x43cbcd => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x3fcu32; cpu.push(v); }
  { let v = 0x4c1a50u32; cpu.push(v); }
  cpu.push(0x43cbe1); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x43cbe4; continue;
 }
 0x43cbe4 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043cbf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43cbf0); }
 let mut pc: u32 = 0x43cbf0;
 loop { match pc {
 0x43cbf0 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43cbf6); f_00461e80(cpu);
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43cca4; continue; }
  pc = 0x43cbff; continue;
 }
 0x43cbff => {
  cpu.poll(); pc = cpu.r32(0x43ccacu32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x43cc06 => {
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50aa50u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43cc39); f_0044b170(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43cc43 => {
  { let v: u32 = cpu.r32(0x50aa50u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50de60u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50de5cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50de64u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50de64u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b28cu32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43cca1); f_00463b70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x43cca4; continue;
 }
 0x43cca4 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ccc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ccc0); }
 let mut pc: u32 = 0x43ccc0;
 loop { match pc {
 0x43ccc0 => {
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50aa4cu32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50aa5cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43ccec); f_00461e60(cpu);
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43ccfb); f_0044b1b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043cd10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43cd10); }
 let mut pc: u32 = 0x43cd10;
 loop { match pc {
 0x43cd10 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x7cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43cd22); f_00470fe0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x6eu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0xa0u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ff8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.edx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x6au32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x79u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.w8(0x77u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0xffdeu16; cpu.w16(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0xad34u16; cpu.w16(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x4227u16; cpu.w16(0x6eu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x7du32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x82u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x83u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32; cpu.w32(0x87u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43cdff); f_00439e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43ce25; continue; }
  pc = 0x43ce06; continue;
 }
 0x43ce06 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x48du32; cpu.push(v); }
  { let v = 0x4c44c8u32; cpu.push(v); }
  cpu.push(0x43ce1a); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ce25 => {
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43ce3c); f_00439c60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43ce45); f_0043a9d0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x28u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x43ceba; continue; }
  pc = 0x43ce53; continue;
 }
 0x43ce53 => {
  { let v: u32 = cpu.r32(0x50b278u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43ce63); f_0043a860(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43ce89; continue; }
  pc = 0x43ce6a; continue;
 }
 0x43ce6a => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x4a1u32; cpu.push(v); }
  { let v = 0x4c44b8u32; cpu.push(v); }
  cpu.push(0x43ce7e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ce89 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43ce94); f_00439e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43ceba; continue; }
  pc = 0x43ce9b; continue;
 }
 0x43ce9b => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x4a7u32; cpu.push(v); }
  { let v = 0x4c44c8u32; cpu.push(v); }
  cpu.push(0x43ceaf); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ceba => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ced0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ced0); }
 let mut pc: u32 = 0x43ced0;
 loop { match pc {
 0x43ced0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x78u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x6au32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x66u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u16 = cpu.r16(0xa0u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0xa4u32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0xa8u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x62u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ff8u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x76u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x75u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x71u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x77u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x7bu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x6u8; cpu.w8(0x73u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43cfb9); f_00439e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43cfdf; continue; }
  pc = 0x43cfc0; continue;
 }
 0x43cfc0 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x546u32; cpu.push(v); }
  { let v = 0x4c44c8u32; cpu.push(v); }
  cpu.push(0x43cfd4); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43cfdf => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043cff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43cff0); }
 let mut pc: u32 = 0x43cff0;
 loop { match pc {
 0x43cff0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x78u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43d002); f_00470fe0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x6au32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x66u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x9cu32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ff8u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x71u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x75u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x6bu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = 0xa7f4u16; cpu.w16(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x780u16; cpu.w16(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x2c0u16; cpu.w16(0x6au32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x7eu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x7fu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x16u32; cpu.w32(0x83u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43d0d2); f_00439e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d0f8; continue; }
  pc = 0x43d0d9; continue;
 }
 0x43d0d9 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x585u32; cpu.push(v); }
  { let v = 0x4c44c8u32; cpu.push(v); }
  cpu.push(0x43d0ed); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d0f8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d110); }
 let mut pc: u32 = 0x43d110;
 loop { match pc {
 0x43d110 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x78u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x509ff8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x62u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x4u8; cpu.w8(0x6bu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x75u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43d161); f_00439e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d185; continue; }
  pc = 0x43d168; continue;
 }
 0x43d168 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x5b4u32; cpu.push(v); }
  { let v = 0x4c44c8u32; cpu.push(v); }
  cpu.push(0x43d17c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d185 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d190); }
 let mut pc: u32 = 0x43d190;
 loop { match pc {
 0x43d190 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x78u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43d1a2); f_00470fe0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x6au32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x66u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x9cu32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ff8u32); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x76u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x75u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x71u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x6bu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = 0xa7f4u16; cpu.w16(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x780u16; cpu.w16(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x2c0u16; cpu.w16(0x6au32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x5u32; cpu.w32(0x7fu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x10u32; cpu.w32(0x83u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43d271); f_00439e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d297; continue; }
  pc = 0x43d278; continue;
 }
 0x43d278 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x5f3u32; cpu.push(v); }
  { let v = 0x4c44c8u32; cpu.push(v); }
  cpu.push(0x43d28c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d297 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d2b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d2b0); }
 let mut pc: u32 = 0x43d2b0;
 loop { match pc {
 0x43d2b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x78u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43d2c2); f_00470fe0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x6au32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x66u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ff8u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x76u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x75u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x71u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x77u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x7bu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x6u8; cpu.w8(0x73u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0xffffu16; cpu.w16(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x780u16; cpu.w16(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x2c0u16; cpu.w16(0x6au32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43d392); f_00439e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d3b8; continue; }
  pc = 0x43d399; continue;
 }
 0x43d399 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x634u32; cpu.push(v); }
  { let v = 0x4c44c8u32; cpu.push(v); }
  cpu.push(0x43d3ad); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d3b8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d3d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d3d0); }
 let mut pc: u32 = 0x43d3d0;
 loop { match pc {
 0x43d3d0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x78u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43d3e2); f_00470fe0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x6au32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x66u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x509ff8u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x76u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x75u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x71u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x77u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x7bu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x6bu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0xffffu16; cpu.w16(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0xce59u16; cpu.w16(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x632cu16; cpu.w16(0x6au32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x3186u16; cpu.w16(0x6cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43d4b4); f_00439e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d4da; continue; }
  pc = 0x43d4bb; continue;
 }
 0x43d4bb => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x675u32; cpu.push(v); }
  { let v = 0x4c44c8u32; cpu.push(v); }
  cpu.push(0x43d4cf); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d4da => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d4f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d4f0); }
 let mut pc: u32 = 0x43d4f0;
 loop { match pc {
 0x43d4f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x43d4f3; continue;
 }
 0x43d4f3 => {
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43d512); f_0043a030(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43d526; continue; }
  pc = 0x43d519; continue;
 }
 0x43d519 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1eu32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43d4f3; continue; }
  pc = 0x43d51f; continue;
 }
 0x43d51f => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d526 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x690u32; cpu.push(v); }
  { let v = 0x4c44d4u32; cpu.push(v); }
  cpu.push(0x43d53a); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d550); }
 let mut pc: u32 = 0x43d550;
 loop { match pc {
 0x43d550 => {
  { let v: u32 = cpu.r32(0x50b290u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43d568); f_00447bb0(cpu);
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax.wrapping_mul(2))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43d58f); f_0043a030(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d5b0; continue; }
  pc = 0x43d596; continue;
 }
 0x43d596 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x6b1u32; cpu.push(v); }
  { let v = 0x4c44d4u32; cpu.push(v); }
  cpu.push(0x43d5aa); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d5b0 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d5c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d5c0); }
 let mut pc: u32 = 0x43d5c0;
 loop { match pc {
 0x43d5c0 => {
  { let v: u32 = cpu.r32(0x50b290u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43d5d8); f_00447bb0(cpu);
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax.wrapping_mul(2))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43d5ff); f_0043a970(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d610); }
 let mut pc: u32 = 0x43d610;
 loop { match pc {
 0x43d610 => {
  { let v: u32 = cpu.r32(0x523034u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax & 0x2u32; cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c44fcu32; cpu.push(v); }
  { let v = 0x4c44f4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x5257f4u32); cpu.push(0x43d643); cpu.call(t);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b280u32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  if !cpu.zf { pc = 0x43d66c; continue; }
  pc = 0x43d652; continue;
 }
 0x43d652 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x704u32; cpu.push(v); }
  { let v = 0x4c44e4u32; cpu.push(v); }
  cpu.push(0x43d666); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d66c => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d680); }
 let mut pc: u32 = 0x43d680;
 loop { match pc {
 0x43d680 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b280u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x525800u32); cpu.push(0x43d692); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d6b5; continue; }
  pc = 0x43d696; continue;
 }
 0x43d696 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x71fu32; cpu.push(v); }
  { let v = 0x4c4508u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43d6af); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d6b5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d6c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d6c0); }
 let mut pc: u32 = 0x43d6c0;
 loop { match pc {
 0x43d6c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43d6e4; continue; }
  pc = 0x43d6c8; continue;
 }
 0x43d6c8 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43d6e4; continue; }
  pc = 0x43d6cd; continue;
 }
 0x43d6cd => {
  { let v: u32 = cpu.r32(0x50b280u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x184u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x525820u32); cpu.push(0x43d6e4); cpu.call(t);
  pc = 0x43d6e4; continue;
 }
 0x43d6e4 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d6f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d6f0); }
 let mut pc: u32 = 0x43d6f0;
 loop { match pc {
 0x43d6f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43d746; continue; }
  pc = 0x43d6f8; continue;
 }
 0x43d6f8 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43d746; continue; }
  pc = 0x43d6fd; continue;
 }
 0x43d6fd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b280u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x180u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x525820u32); cpu.push(0x43d717); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x43d727; continue; }
  pc = 0x43d71c; continue;
 }
 0x43d71c => {
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if cpu.zf { pc = 0x43d727; continue; }
  pc = 0x43d721; continue;
 }
 0x43d721 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d727 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x75au32; cpu.push(v); }
  { let v = 0x4c4534u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43d740); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d746 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x74au32; cpu.push(v); }
  { let v = 0x4c4520u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43d75f); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d770); }
 let mut pc: u32 = 0x43d770;
 loop { match pc {
 0x43d770 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43d7aa; continue; }
  pc = 0x43d778; continue;
 }
 0x43d778 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43d7aa; continue; }
  pc = 0x43d77d; continue;
 }
 0x43d77d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b280u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x189u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x525820u32); cpu.push(0x43d79a); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x43d7c6; continue; }
  pc = 0x43d79f; continue;
 }
 0x43d79f => {
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if cpu.zf { pc = 0x43d7c6; continue; }
  pc = 0x43d7a4; continue;
 }
 0x43d7a4 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d7aa => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x777u32; cpu.push(v); }
  { let v = 0x4c4550u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43d7c3); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43d7c6; continue;
 }
 0x43d7c6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d7d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d7d0); }
 let mut pc: u32 = 0x43d7d0;
 loop { match pc {
 0x43d7d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43d7f5; continue; }
  pc = 0x43d7d8; continue;
 }
 0x43d7d8 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43d7f5; continue; }
  pc = 0x43d7dd; continue;
 }
 0x43d7dd => {
  { let v: u32 = cpu.r32(0x50b280u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x18bu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x525820u32); cpu.push(0x43d7f4); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d7f5 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x78fu32; cpu.push(v); }
  { let v = 0x4c4564u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43d80e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043d820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43d820); }
 let mut pc: u32 = 0x43d820;
 loop { match pc {
 0x43d820 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x43dd40; continue; }
  pc = 0x43d835; continue;
 }
 0x43d835 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43dd40; continue; }
  pc = 0x43d83e; continue;
 }
 0x43d83e => {
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 9u32); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x50a440u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x43d861; continue; }
  pc = 0x43d84d; continue;
 }
 0x43d84d => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x7d6u32; cpu.push(v); }
  { let v = 0x4c45a8u32; cpu.push(v); }
  pc = 0x43dd4f; continue;
 }
 0x43d861 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50a448u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50a44cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50a450u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50a454u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x50a45cu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x50a45eu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x50a460u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x22u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x50a462u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50a458u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1fdu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50a63du32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x50a635u32.wrapping_add(cpu.ebp), v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x50a464u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43d901); f_004389e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d929; continue; }
  pc = 0x43d908; continue;
 }
 0x43d908 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x7f4u32; cpu.push(v); }
  { let v = 0x4c26f0u32; cpu.push(v); }
  cpu.push(0x43d91c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d929 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x50b298u32, v); }
  cpu.push(0x43d93e); f_00438b90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d966; continue; }
  pc = 0x43d945; continue;
 }
 0x43d945 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x806u32; cpu.push(v); }
  { let v = 0x4c0538u32; cpu.push(v); }
  cpu.push(0x43d959); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d966 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x50a569u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = 0x4c458cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43d980); f_0044af30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d9a8; continue; }
  pc = 0x43d987; continue;
 }
 0x43d987 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x810u32; cpu.push(v); }
  { let v = 0x4bf090u32; cpu.push(v); }
  cpu.push(0x43d99b); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d9a8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43d9c7); f_00438bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43d9ef; continue; }
  pc = 0x43d9ce; continue;
 }
 0x43d9ce => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x81au32; cpu.push(v); }
  { let v = 0x4c0510u32; cpu.push(v); }
  cpu.push(0x43d9e2); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43d9ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0xffu32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43da10); f_00438e30(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43da1d); f_004041c0(cpu);
  { let v: u8 = cpu.r8(0x34u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), 0x23u8); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x50a56du32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x43dacf; continue; }
  pc = 0x43da42; continue;
 }
 0x43da42 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x43da44; continue;
 }
 0x43da44 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x7bu8); }
  if !cpu.zf { pc = 0x43dab4; continue; }
  pc = 0x43da5f; continue;
 }
 0x43da5f => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.edi)), 0x3au8); }
  if !cpu.zf { pc = 0x43dab4; continue; }
  pc = 0x43da65; continue;
 }
 0x43da65 => {
  { let v: u32 = cpu.r8(0x30u32.wrapping_add(cpu.esp)) as i8 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x43dab0; continue; }
  pc = 0x43da73; continue;
 }
 0x43da73 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r8(0x34u32.wrapping_add(cpu.esp)) as i8 as i32 as u32; cpu.edi = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if !cpu.zf { pc = 0x43dab0; continue; }
  pc = 0x43da81; continue;
 }
 0x43da81 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x5u32); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50a635u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x50a56du32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x43dac3; continue;
 }
 0x43dab0 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x43dab4; continue;
 }
 0x43dab4 => {
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if cpu.zf { pc = 0x43dd66; continue; }
  pc = 0x43dac3; continue;
 }
 0x43dac3 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { cpu.poll(); pc = 0x43da44; continue; }
  pc = 0x43dacf; continue;
 }
 0x43dacf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x50de58u32.wrapping_add(cpu.eax.wrapping_mul(2)))); }
  if !cpu.cf { pc = 0x43dd01; continue; }
  pc = 0x43daec; continue;
 }
 0x43daec => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43dd01; continue; }
  pc = 0x43daf8; continue;
 }
 0x43daf8 => {
  { let v: u32 = 0x4c4144u32; cpu.edi = v; }
  cpu.push(0x43db02); f_00453df0(cpu);
  pc = 0x43db02; continue;
 }
 0x43db02 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x43db26; continue; }
  pc = 0x43db0a; continue;
 }
 0x43db0a => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x43db22; continue; }
  pc = 0x43db0e; continue;
 }
 0x43db0e => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x43db26; continue; }
  pc = 0x43db18; continue;
 }
 0x43db18 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x43db02; continue; }
  pc = 0x43db22; continue;
 }
 0x43db22 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43db2b; continue;
 }
 0x43db26 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x43db2b; continue;
 }
 0x43db2b => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43dbbe; continue; }
  pc = 0x43db37; continue;
 }
 0x43db37 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v: u16 = cpu.r8(0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) as u16; cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43db62); f_004807c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43dbbe; continue; }
  pc = 0x43db69; continue;
 }
 0x43db69 => {
  cpu.push(0x43db6e); f_00439b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50a450u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x8u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x43dbb0; continue; }
  pc = 0x43db81; continue;
 }
 0x43db81 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x50a56du32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x43dcec; continue;
 }
 0x43dbb0 => {
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x43dcec; continue;
 }
 0x43dbbe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43dbf4; continue; }
  pc = 0x43dbd7; continue;
 }
 0x43dbd7 => {
  { cpu.sub8((cpu.ecx as u8), 0xdu8); }
  if cpu.zf { pc = 0x43dbf4; continue; }
  pc = 0x43dbdc; continue;
 }
 0x43dbdc => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x50de58u32.wrapping_add(cpu.eax))); }
  if !cpu.cf { pc = 0x43dbf0; continue; }
  pc = 0x43dbe7; continue;
 }
 0x43dbe7 => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.edx)), 0x20u8); }
  if (cpu.cf || cpu.zf) { pc = 0x43dbf0; continue; }
  pc = 0x43dbed; continue;
 }
 0x43dbed => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x43dbf0; continue;
 }
 0x43dbf0 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x43dbf4; continue;
 }
 0x43dbf4 => {
  { cpu.sub8((cpu.ecx as u8), 0x7bu8); }
  if !cpu.zf { pc = 0x43dc1a; continue; }
  pc = 0x43dbf9; continue;
 }
 0x43dbf9 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.edx)), 0x2au8); }
  if !cpu.zf { pc = 0x43dc1a; continue; }
  pc = 0x43dbff; continue;
 }
 0x43dbff => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x50a56du32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  pc = 0x43dc1a; continue;
 }
 0x43dc1a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x40u8); }
  if !cpu.zf { pc = 0x43dc56; continue; }
  pc = 0x43dc2f; continue;
 }
 0x43dc2f => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x50a56du32.wrapping_add(cpu.ebp).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x43dc56; continue;
 }
 0x43dc56 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax.wrapping_mul(2))); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if cpu.cf { pc = 0x43dceb; continue; }
  pc = 0x43dc6c; continue;
 }
 0x43dc6c => {
  { cpu.sub8((cpu.eax as u8), 0x7bu8); }
  if !cpu.zf { pc = 0x43dc9d; continue; }
  pc = 0x43dc70; continue;
 }
 0x43dc70 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), 0x23u8); }
  if cpu.zf { pc = 0x43dc98; continue; }
  pc = 0x43dc79; continue;
 }
 0x43dc79 => {
  { cpu.sub8((cpu.eax as u8), 0xa7u8); }
  if !cpu.zf { pc = 0x43dceb; continue; }
  pc = 0x43dc7d; continue;
 }
 0x43dc7d => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_sub(0x30u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43dc8c); f_00439e20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50a458u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x43dceb; continue;
 }
 0x43dc98 => {
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  pc = 0x43dceb; continue;
 }
 0x43dc9d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50a458u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43dcaa); f_00439b10(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50a450u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x8u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x43dce7; continue; }
  pc = 0x43dcc0; continue;
 }
 0x43dcc0 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x50a56du32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x43dceb; continue;
 }
 0x43dce7 => {
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x43dceb; continue;
 }
 0x43dceb => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x43dcec; continue;
 }
 0x43dcec => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x50de58u32.wrapping_add(cpu.edx.wrapping_mul(2)))); }
  if cpu.cf { cpu.poll(); pc = 0x43daec; continue; }
  pc = 0x43dd01; continue;
 }
 0x43dd01 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x50a440u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x50a458u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi & 0xffu32; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43dd21); f_00439b80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x50a639u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43dd40 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x7d0u32; cpu.push(v); }
  { let v = 0x4c4578u32; cpu.push(v); }
  pc = 0x43dd4f; continue;
 }
 0x43dd4f => {
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43dd59); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43dd5c; continue;
 }
 0x43dd5c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43dd66 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43dd72); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43dd5c; continue; }
  pc = 0x43dd79; continue;
 }
 0x43dd79 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x861u32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43dd8d); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043dda0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43dda0); }
 let mut pc: u32 = 0x43dda0;
 loop { match pc {
 0x43dda0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x43de61; continue; }
  pc = 0x43ddb0; continue;
 }
 0x43ddb0 => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43de61; continue; }
  pc = 0x43ddb9; continue;
 }
 0x43ddb9 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 9u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50a440u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x43dded; continue; }
  pc = 0x43ddca; continue;
 }
 0x43ddca => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x97cu32; cpu.push(v); }
  { let v = 0x4c45bcu32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43dde3); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43dded => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub8((cpu.edx as u8), 0x23u8); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x43de7d; continue; }
  pc = 0x43de02; continue;
 }
 0x43de02 => {
  { let v: u32 = cpu.r32(0x50a569u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.edi, 1u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  pc = 0x43de1d; continue;
 }
 0x43de1d => {
  { cpu.sub8(cpu.r8(0xfffffffeu32.wrapping_add(cpu.eax)), 0x7bu8); }
  if !cpu.zf { pc = 0x43de40; continue; }
  pc = 0x43de23; continue;
 }
 0x43de23 => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)), 0x3au8); }
  if !cpu.zf { pc = 0x43de40; continue; }
  pc = 0x43de29; continue;
 }
 0x43de29 => {
  { let v: u32 = (cpu.edx as u8) as i8 as i32 as u32; cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if !cpu.zf { pc = 0x43de40; continue; }
  pc = 0x43de34; continue;
 }
 0x43de34 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.ebp = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if cpu.zf { pc = 0x43de4e; continue; }
  pc = 0x43de40; continue;
 }
 0x43de40 => {
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x43de7d; continue; }
  pc = 0x43de4c; continue;
 }
 0x43de4c => {
  cpu.poll(); pc = 0x43de1d; continue;
 }
 0x43de4e => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esi, 0x5u32); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43de61 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x976u32; cpu.push(v); }
  { let v = 0x4c4578u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43de7a); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43de7d; continue;
 }
 0x43de7d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043de90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43de90); }
 let mut pc: u32 = 0x43de90;
 loop { match pc {
 0x43de90 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xccu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x43df85; continue; }
  pc = 0x43dea4; continue;
 }
 0x43dea4 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43df85; continue; }
  pc = 0x43dead; continue;
 }
 0x43dead => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 9u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x50a440u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x43ded2; continue; }
  pc = 0x43debe; continue;
 }
 0x43debe => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x9ceu32; cpu.push(v); }
  { let v = 0x4c45bcu32; cpu.push(v); }
  pc = 0x43df94; continue;
 }
 0x43ded2 => {
  { let v: u32 = cpu.r32(0xe0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xdcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43def5); f_0043dda0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43dfa1; continue; }
  pc = 0x43df00; continue;
 }
 0x43df00 => {
  { let v: u32 = cpu.r32(0x50a569u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax.wrapping_mul(2))); cpu.esi = v; }
  pc = 0x43df1b; continue;
 }
 0x43df1b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x40u8); }
  if cpu.zf { pc = 0x43df3e; continue; }
  pc = 0x43df22; continue;
 }
 0x43df22 => {
  { cpu.sub8((cpu.eax as u8), 0x7cu8); }
  if cpu.zf { pc = 0x43df3e; continue; }
  pc = 0x43df26; continue;
 }
 0x43df26 => {
  { cpu.sub8((cpu.eax as u8), 0x23u8); }
  if cpu.zf { pc = 0x43df3e; continue; }
  pc = 0x43df2a; continue;
 }
 0x43df2a => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xcu32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, 0xc8u32); }
  if cpu.zf { pc = 0x43df74; continue; }
  pc = 0x43df3c; continue;
 }
 0x43df3c => {
  pc = 0x43df43; continue;
 }
 0x43df3e => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x43df43; continue;
 }
 0x43df43 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { cpu.poll(); pc = 0x43df1b; continue; }
  pc = 0x43df47; continue;
 }
 0x43df47 => {
  { let v: u32 = cpu.r32(0xe4u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0xcu32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xccu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43df74 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x9fdu32; cpu.push(v); }
  { let v = 0x4c45d0u32; cpu.push(v); }
  pc = 0x43df94; continue;
 }
 0x43df85 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0x9c8u32; cpu.push(v); }
  { let v = 0x4c4578u32; cpu.push(v); }
  pc = 0x43df94; continue;
 }
 0x43df94 => {
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43df9e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43dfa1; continue;
 }
 0x43dfa1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xccu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043dfb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43dfb0); }
 let mut pc: u32 = 0x43dfb0;
 loop { match pc {
 0x43dfb0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0x50a444u32; cpu.esi = v; }
  pc = 0x43dfb9; continue;
 }
 0x43dfb9 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43dfed; continue; }
  pc = 0x43dfc0; continue;
 }
 0x43dfc0 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x43dfed; continue; }
  pc = 0x43dfc5; continue;
 }
 0x43dfc5 => {
  { let v: u32 = cpu.r32(0x50aa60u32); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50aa54u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43dfea); f_0043e0a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x43dfed; continue;
 }
 0x43dfed => {
  { let v: u32 = cpu.esi.wrapping_add(0x201u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0x50aa47u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43dfb9; continue; }
  pc = 0x43dffc; continue;
 }
 0x43dffc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e010); }
 let mut pc: u32 = 0x43e010;
 loop { match pc {
 0x43e010 => {
  { let v: u32 = 0x50a444u32; cpu.eax = v; }
  pc = 0x43e015; continue;
 }
 0x43e015 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x201u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x50aa47u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43e015; continue; }
  pc = 0x43e027; continue;
 }
 0x43e027 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e030); }
 let mut pc: u32 = 0x43e030;
 loop { match pc {
 0x43e030 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x43e07d; continue; }
  pc = 0x43e038; continue;
 }
 0x43e038 => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43e07d; continue; }
  pc = 0x43e03d; continue;
 }
 0x43e03d => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 9u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50a440u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x43e06d; continue; }
  pc = 0x43e04e; continue;
 }
 0x43e04e => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xa5du32; cpu.push(v); }
  { let v = 0x4c4610u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43e067); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e06d => {
  { let v: u32 = 0x1u32; cpu.w32(0x50a444u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e07d => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xa57u32; cpu.push(v); }
  { let v = 0x4c45e0u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43e096); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e05f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e05f); }
 let mut pc: u32 = 0x43e05f;
 loop { match pc {
 0x43e05f => {
  cpu.unimplemented(0x43e05f, "Sti");
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e07f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e07f); }
 let mut pc: u32 = 0x43e07f;
 loop { match pc {
 0x43e07f => {
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x57u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.ecx >> 8) as u8)); cpu.w8(0x57u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8) | cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xffffffe0u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.ecx >> 8) as u8)); cpu.w8(0xffffffe0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x5cu32.wrapping_add(cpu.eax)).wrapping_add(((cpu.ecx >> 8) as u8)); cpu.w8(0x5cu32.wrapping_add(cpu.eax), v); }
  cpu.unimplemented(0x43e08e, "Sti");
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = 0x5du32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e09c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e09c); }
 let mut pc: u32 = 0x43e09c;
 loop { match pc {
 0x43e09c => {
  {  }
  {  }
  {  }
  {  }
  f_0043e0a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e0a0); }
 let mut pc: u32 = 0x43e0a0;
 loop { match pc {
 0x43e0a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 9u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50a458u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43e0c8); f_00439be0(cpu);
  { let v: u32 = cpu.r32(0x50a448u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509ff8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50a454u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50a44cu32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50aa58u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43e108); f_00447b20(cpu);
  { let v: u16 = cpu.r16(0x50a45eu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x50a45cu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x50a460u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x50a462u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50a569u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50a635u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u16 = cpu.r16(0x50a56du32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2))); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.r32(0x50de58u32.wrapping_add(cpu.eax))); }
  if !cpu.cf { pc = 0x43e516; continue; }
  pc = 0x43e17f; continue;
 }
 0x43e17f => {
  pc = 0x43e185; continue;
 }
 0x43e181 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  pc = 0x43e185; continue;
 }
 0x43e185 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x43e516; continue; }
  pc = 0x43e191; continue;
 }
 0x43e191 => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x23u8); }
  { let v: u8 = (cpu.eax as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  if !cpu.zf { pc = 0x43e1b2; continue; }
  pc = 0x43e1a2; continue;
 }
 0x43e1a2 => {
  { let v: u32 = cpu.r32(0x50a63du32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x43e1b2; continue;
 }
 0x43e1b2 => {
  { let v: u32 = 0x50a56du32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if !cpu.zf { pc = 0x43e257; continue; }
  pc = 0x43e1c6; continue;
 }
 0x43e1c6 => {
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x43e1c8; continue;
 }
 0x43e1c8 => {
  { let v: u32 = cpu.r32(0x50a458u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43e1dc); f_00439b80(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x509ffcu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50a454u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50a44cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf == cpu.of) { pc = 0x43e24f; continue; }
  pc = 0x43e203; continue;
 }
 0x43e203 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x2u32); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x43e227; continue; }
  pc = 0x43e221; continue;
 }
 0x43e221 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x43e24f; continue; }
  pc = 0x43e227; continue;
 }
 0x43e227 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x43e23f; continue; }
  pc = 0x43e239; continue;
 }
 0x43e239 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x43e24f; continue; }
  pc = 0x43e23f; continue;
 }
 0x43e23f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x43e1c8; continue; }
  pc = 0x43e24d; continue;
 }
 0x43e24d => {
  pc = 0x43e257; continue;
 }
 0x43e24f => {
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  pc = 0x43e257; continue;
 }
 0x43e257 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43e4cd; continue; }
  pc = 0x43e263; continue;
 }
 0x43e263 => {
  { let v: u32 = 0x4c4144u32; cpu.ebp = v; }
  cpu.push(0x43e26d); f_00453df0(cpu);
  pc = 0x43e26d; continue;
 }
 0x43e26d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x43e292; continue; }
  pc = 0x43e276; continue;
 }
 0x43e276 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x43e28e; continue; }
  pc = 0x43e27a; continue;
 }
 0x43e27a => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x43e292; continue; }
  pc = 0x43e284; continue;
 }
 0x43e284 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x2u32); cpu.ebp = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x43e26d; continue; }
  pc = 0x43e28e; continue;
 }
 0x43e28e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43e297; continue;
 }
 0x43e292 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x43e297; continue;
 }
 0x43e297 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43e2f7; continue; }
  pc = 0x43e29b; continue;
 }
 0x43e29b => {
  { let v: u32 = cpu.r32(0x50a569u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v: u16 = cpu.r8(0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))) as u16; cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43e2ca); f_004807c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43e2f7; continue; }
  pc = 0x43e2d1; continue;
 }
 0x43e2d1 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50a458u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43e2f1); f_00439890(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.ebx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x43e2f7; continue;
 }
 0x43e2f7 => {
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  if cpu.cf { pc = 0x43e4cd; continue; }
  pc = 0x43e300; continue;
 }
 0x43e300 => {
  { cpu.sub8((cpu.ebx as u8), 0x40u8); }
  if cpu.zf { pc = 0x43e4cd; continue; }
  pc = 0x43e309; continue;
 }
 0x43e309 => {
  { cpu.sub8((cpu.ebx as u8), 0x7bu8); }
  if cpu.zf { pc = 0x43e3dc; continue; }
  pc = 0x43e312; continue;
 }
 0x43e312 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50a569u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50a458u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43e353); f_004399c0(cpu);
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x43e376; continue; }
  pc = 0x43e368; continue;
 }
 0x43e368 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x43e376; continue; }
  pc = 0x43e36e; continue;
 }
 0x43e36e => {
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  pc = 0x43e376; continue;
 }
 0x43e376 => {
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  if !cpu.zf { pc = 0x43e4cd; continue; }
  pc = 0x43e37f; continue;
 }
 0x43e37f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x43e4cd; continue; }
  pc = 0x43e395; continue;
 }
 0x43e395 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x43e3ac; continue; }
  pc = 0x43e39f; continue;
 }
 0x43e39f => {
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  pc = 0x43e4cd; continue;
 }
 0x43e3ac => {
  { cpu.sub32(cpu.r32(0x50b298u32), cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x43e4cd; continue; }
  pc = 0x43e3b8; continue;
 }
 0x43e3b8 => {
  { let v: u32 = cpu.r32(0x50b2a8u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43e3c6); f_00436ef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43e4f5; continue; }
  pc = 0x43e3d1; continue;
 }
 0x43e3d1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x50b298u32)); cpu.w32(0x50b298u32, v); }
  pc = 0x43e4cd; continue;
 }
 0x43e3dc => {
  { let v: u32 = cpu.r32(0x50a569u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x23u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x43e445; continue; }
  pc = 0x43e3fa; continue;
 }
 0x43e3fa => {
  { let v: u32 = cpu.sub32(cpu.ecx, 0x7u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x43e438; continue; }
  pc = 0x43e3ff; continue;
 }
 0x43e3ff => {
  { let v: u32 = cpu.sub32(cpu.ecx, 0x7du32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x43e4cd; continue; }
  pc = 0x43e408; continue;
 }
 0x43e408 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x30u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43e417); f_00439e20(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50a458u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43e430); f_00439be0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43e4cc; continue;
 }
 0x43e438 => {
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  pc = 0x43e4cd; continue;
 }
 0x43e445 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x30u32); cpu.eax = v; }
  if cpu.zf { pc = 0x43e49c; continue; }
  pc = 0x43e452; continue;
 }
 0x43e452 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x43e47a; continue; }
  pc = 0x43e455; continue;
 }
 0x43e455 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x43e4cc; continue; }
  pc = 0x43e458; continue;
 }
 0x43e458 => {
  { let v: u32 = 0xf800u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x6000u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x800u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x43e4cc; continue;
 }
 0x43e47a => {
  { let v: u32 = 0x94b2u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x528au32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x841u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x43e4cc; continue;
 }
 0x43e49c => {
  { let v: u16 = cpu.r16(0x50a45cu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x50a45eu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x50a460u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x50a462u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x43e4cc; continue;
 }
 0x43e4cc => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x43e4cd; continue;
 }
 0x43e4cd => {
  { let v: u32 = cpu.r32(0x50a569u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x50de58u32.wrapping_add(cpu.eax))); }
  if cpu.cf { cpu.poll(); pc = 0x43e181; continue; }
  pc = 0x43e4e8; continue;
 }
 0x43e4e8 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e4f5 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xbe4u32; cpu.push(v); }
  { let v = 0x4c446cu32; cpu.push(v); }
  cpu.push(0x43e509); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e516 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e530); }
 let mut pc: u32 = 0x43e530;
 loop { match pc {
 0x43e530 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x43e5aa; continue; }
  pc = 0x43e538; continue;
 }
 0x43e538 => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43e5aa; continue; }
  pc = 0x43e53d; continue;
 }
 0x43e53d => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 9u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50a440u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x43e56d; continue; }
  pc = 0x43e54e; continue;
 }
 0x43e54e => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xc1au32; cpu.push(v); }
  { let v = 0x4c4628u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43e567); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e56d => {
  { let v: u32 = 0x0u32; cpu.w32(0x50a440u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x50a569u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43e583); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43e5a4; continue; }
  pc = 0x43e58a; continue;
 }
 0x43e58a => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xc2au32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43e59e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e5a4 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e5aa => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xc14u32; cpu.push(v); }
  { let v = 0x4c45e0u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43e5c3); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e5d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e5d0); }
 let mut pc: u32 = 0x43e5d0;
 loop { match pc {
 0x43e5d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b294u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e5e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e5e0); }
 let mut pc: u32 = 0x43e5e0;
 loop { match pc {
 0x43e5e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  if cpu.zf { pc = 0x43e61a; continue; }
  pc = 0x43e5e9; continue;
 }
 0x43e5e9 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x43e649; continue; }
  pc = 0x43e5ec; continue;
 }
 0x43e5ec => {
  { let v: u32 = cpu.r32(0x50b2a4u32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43e5f9); f_00436ef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43e649; continue; }
  pc = 0x43e600; continue;
 }
 0x43e600 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xc99u32; cpu.push(v); }
  { let v = 0x4c446cu32; cpu.push(v); }
  cpu.push(0x43e614); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e61a => {
  { let v: u32 = cpu.r32(0x50b2a0u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43e628); f_00436ef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43e649; continue; }
  pc = 0x43e62f; continue;
 }
 0x43e62f => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xc90u32; cpu.push(v); }
  { let v = 0x4c446cu32; cpu.push(v); }
  cpu.push(0x43e643); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e649 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e650); }
 let mut pc: u32 = 0x43e650;
 loop { match pc {
 0x43e650 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43e665; continue; }
  pc = 0x43e658; continue;
 }
 0x43e658 => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.sf == cpu.of) { pc = 0x43e665; continue; }
  pc = 0x43e65d; continue;
 }
 0x43e65d => {
  { let v: u32 = cpu.r32(0x50b26cu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e665 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e670); }
 let mut pc: u32 = 0x43e670;
 loop { match pc {
 0x43e670 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50aa4cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e680); }
 let mut pc: u32 = 0x43e680;
 loop { match pc {
 0x43e680 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43e6be; continue; }
  pc = 0x43e68f; continue;
 }
 0x43e68f => {
  cpu.poll(); pc = cpu.r32(0x43e6c4u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x43e696 => {
  { let v: u16 = 0xce59u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e69b => {
  { let v: u16 = 0xa514u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e6a0 => {
  { let v: u16 = 0x632cu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e6a5 => {
  { let v: u16 = 0x6e0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e6aa => {
  { let v: u16 = 0x320u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e6af => {
  { let v: u16 = 0xf800u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e6b4 => {
  { let v: u16 = 0x6000u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e6b9 => {
  { let v: u16 = 0x3186u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e6be => {
  { let v: u16 = cpu.or16((cpu.eax as u16), 0xffffu16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e6f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e6f0); }
 let mut pc: u32 = 0x43e6f0;
 loop { match pc {
 0x43e6f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43e708; continue; }
  pc = 0x43e6f8; continue;
 }
 0x43e6f8 => {
  { cpu.sub32(cpu.eax, 0x1eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43e708; continue; }
  pc = 0x43e6fd; continue;
 }
 0x43e6fd => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50a010u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e708 => {
  { let v = 0x4c4414u32; cpu.push(v); }
  { let v = 0xd16u32; cpu.push(v); }
  { let v = 0x4c4480u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43e721); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e730); }
 let mut pc: u32 = 0x43e730;
 loop { match pc {
 0x43e730 => {
  { let v: u32 = cpu.r32(0x50b2b0u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e740); }
 let mut pc: u32 = 0x43e740;
 loop { match pc {
 0x43e740 => {
  { let v: u32 = cpu.r32(0x50b2b0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43e74e; continue; }
  pc = 0x43e749; continue;
 }
 0x43e749 => {
  cpu.push(0x43e74e); f_0043f130(cpu);
  pc = 0x43e74e; continue;
 }
 0x43e74e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2bcu32, v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b2c0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50b2c4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2c8u32, v); }
  cpu.push(0x43e77b); f_00439e20(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2ccu32, v); }
  { let v: u16 = 0xffffu16; cpu.w16(0x50b2d0u32, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = 0x632cu16; cpu.w16(0x50b2d2u32, v); }
  { let v: u16 = 0x0u16; cpu.w16(0x50b2d4u32, v); }
  { let v: u16 = 0x0u16; cpu.w16(0x50b2d6u32, v); }
  { let v: u32 = 0x64u32; cpu.w32(0x50b4b1u32, v); }
  cpu.push(0x43e7bb); f_00453df0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c469cu32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x43e7c8); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4688u32; cpu.push(v); }
  { let v = 0x50b2d8u32; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x43e7dc); cpu.call(t);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b4b8u32; cpu.push(v); }
  { let v = 0x50b2b4u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43e7fa); f_0043d820(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43e81b; continue; }
  pc = 0x43e801; continue;
 }
 0x43e801 => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0xcdu32; cpu.push(v); }
  { let v = 0x4c4640u32; cpu.push(v); }
  cpu.push(0x43e815); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e81b => {
  { let v: u32 = cpu.or32(cpu.ecx, 0xffffffffu32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4c4u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4c8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4d0u32, v); }
  { let v: u8 = cpu.r8(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b4ccu32, v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x50b4c0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2b0u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e850); }
 let mut pc: u32 = 0x43e850;
 loop { match pc {
 0x43e850 => {
  { let v: u32 = cpu.r32(0x50b2b0u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x43e862; continue; }
  pc = 0x43e85d; continue;
 }
 0x43e85d => {
  cpu.push(0x43e862); f_0043f130(cpu);
  pc = 0x43e862; continue;
 }
 0x43e862 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2bcu32, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b2c0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50b2c4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2c8u32, v); }
  cpu.push(0x43e88e); f_00439e20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2ccu32, v); }
  { let v: u16 = 0xffffu16; cpu.w16(0x50b2d0u32, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = 0x632cu16; cpu.w16(0x50b2d2u32, v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x50b2d4u32, v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x50b2d6u32, v); }
  { let v: u32 = 0x64u32; cpu.w32(0x50b4b1u32, v); }
  cpu.push(0x43e8ca); f_00453df0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c469cu32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x43e8d7); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4688u32; cpu.push(v); }
  { let v = 0x50b2d8u32; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x43e8eb); cpu.call(t);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b4b8u32; cpu.push(v); }
  { let v = 0x50b2b4u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43e909); f_0043d820(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43e92f; continue; }
  pc = 0x43e910; continue;
 }
 0x43e910 => {
  { let v = 0x2au32; cpu.push(v); }
  { let v = 0x2au32; cpu.push(v); }
  { let v = 0x50b4b8u32; cpu.push(v); }
  { let v = 0x50b2b4u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43e925); f_0043d820(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43e92f; continue; }
  pc = 0x43e92c; continue;
 }
 0x43e92c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43e92f => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4c4u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4c8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4ccu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4d0u32, v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x50b4d4u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x50b4c0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2b0u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043e980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43e980); }
 let mut pc: u32 = 0x43e980;
 loop { match pc {
 0x43e980 => {
  { let v: u32 = cpu.r32(0x50b2b0u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x43e992; continue; }
  pc = 0x43e98d; continue;
 }
 0x43e98d => {
  cpu.push(0x43e992); f_0043f130(cpu);
  pc = 0x43e992; continue;
 }
 0x43e992 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2bcu32, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b2c0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50b2c4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2c8u32, v); }
  cpu.push(0x43e9be); f_00439e20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2ccu32, v); }
  { let v: u16 = 0xffffu16; cpu.w16(0x50b2d0u32, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = 0x632cu16; cpu.w16(0x50b2d2u32, v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x50b2d4u32, v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x50b2d6u32, v); }
  { let v: u32 = 0x64u32; cpu.w32(0x50b4b1u32, v); }
  cpu.push(0x43e9fa); f_00453df0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c469cu32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x43ea07); f_004632b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4688u32; cpu.push(v); }
  { let v = 0x50b2d8u32; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x43ea1b); cpu.call(t);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b4b8u32; cpu.push(v); }
  { let v = 0x50b2b4u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43ea39); f_0043d820(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43ea43; continue; }
  pc = 0x43ea40; continue;
 }
 0x43ea40 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ea43 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4c4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50b4c8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4ccu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50b4d0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x50b4bcu32, v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x50b4d4u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x50b4c0u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b554u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50b2b0u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043eab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43eab0); }
 let mut pc: u32 = 0x43eab0;
 loop { match pc {
 0x43eab0 => {
  { let v: u32 = cpu.r32(0x50b2b0u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43eabf; continue; }
  pc = 0x43eaba; continue;
 }
 0x43eaba => {
  cpu.push(0x43eabf); f_0043f130(cpu);
  pc = 0x43eabf; continue;
 }
 0x43eabf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2bcu32, v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x50b4bcu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b2c0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50b2c4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2c8u32, v); }
  cpu.push(0x43eaf6); f_00439e20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2ccu32, v); }
  { let v: u16 = 0xffffu16; cpu.w16(0x50b2d0u32, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = 0x632cu16; cpu.w16(0x50b2d2u32, v); }
  { let v: u16 = 0x0u16; cpu.w16(0x50b2d4u32, v); }
  { let v: u16 = 0x0u16; cpu.w16(0x50b2d6u32, v); }
  { let v: u32 = 0x64u32; cpu.w32(0x50b4b1u32, v); }
  cpu.push(0x43eb36); f_00453df0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x43eb3e); f_00463150(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4000u32; cpu.push(v); }
  { let v = 0x50b2d8u32; cpu.push(v); }
  let t = cpu.r32(0x52584cu32); cpu.push(0x43eb52); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = 0x50b2d8u32; cpu.push(v); }
  cpu.push(0x43eb5f); f_00438980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43eb8a; continue; }
  pc = 0x43eb66; continue;
 }
 0x43eb66 => {
  cpu.push(0x43eb6b); f_00453df0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x43eb73); f_00463150(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c3facu32; cpu.push(v); }
  { let v = 0x50b2d8u32; cpu.push(v); }
  let t = cpu.r32(0x5256c0u32); cpu.push(0x43eb87); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43eb8a; continue;
 }
 0x43eb8a => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b4b8u32; cpu.push(v); }
  { let v = 0x50b2b4u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43eba5); f_0043d820(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43ebc7; continue; }
  pc = 0x43ebac; continue;
 }
 0x43ebac => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0x1fbu32; cpu.push(v); }
  { let v = 0x4c4640u32; cpu.push(v); }
  cpu.push(0x43ebc0); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ebc7 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x43ebf7; continue; }
  pc = 0x43ebd0; continue;
 }
 0x43ebd0 => {
  { let v: u32 = cpu.or32(cpu.ecx, 0xffffffffu32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x50b4c0u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4c4u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4c8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4ccu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4d0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2b0u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ebf7 => {
  { let v: u32 = cpu.or32(cpu.ecx, 0xffffffffu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b4c8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4c4u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b4ccu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b4d0u32, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x50b4c0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50b2b0u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ec20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ec20); }
 let mut pc: u32 = 0x43ec20;
 loop { match pc {
 0x43ec20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x43ecaf; continue; }
  pc = 0x43ec2f; continue;
 }
 0x43ec2f => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43ecaf; continue; }
  pc = 0x43ec34; continue;
 }
 0x43ec34 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x50b55cu32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b5dcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b5e0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b5e4u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b5e8u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x50b5ecu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x50b5edu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b558u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ecaf => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0x241u32; cpu.push(v); }
  { let v = 0x4c3008u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43ecc8); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ece0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ece0); }
 let mut pc: u32 = 0x43ece0;
 loop { match pc {
 0x43ece0 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ecf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ecf0); }
 let mut pc: u32 = 0x43ecf0;
 loop { match pc {
 0x43ecf0 => {
  { let v = 0x1e0u32; cpu.push(v); }
  { let v = 0x280u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x43ed03); f_00447b20(cpu);
  { let v: u32 = cpu.r32(0x50b2b0u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43ed15; continue; }
  pc = 0x43ed0f; continue;
 }
 0x43ed0f => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43ed15 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.ebx; cpu.push(v); }
  if cpu.zf { pc = 0x43f05f; continue; }
  pc = 0x43ed2d; continue;
 }
 0x43ed2d => {
  { let v: u32 = cpu.r32(0x50b4c0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43f05f; continue; }
  pc = 0x43ed40; continue;
 }
 0x43ed40 => {
  cpu.poll(); pc = cpu.r32(0x43f100u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x43ed47 => {
  { let v: u32 = 0x4fa524u32; cpu.ebp = v; }
  { let v: u32 = 0x50b4d4u32; cpu.eax = v; }
  pc = 0x43ed51; continue;
 }
 0x43ed51 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43ed7a; continue; }
  pc = 0x43ed5c; continue;
 }
 0x43ed5c => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x43ed76; continue; }
  pc = 0x43ed60; continue;
 }
 0x43ed60 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43ed7a; continue; }
  pc = 0x43ed6c; continue;
 }
 0x43ed6c => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x2u32); cpu.ebp = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x43ed51; continue; }
  pc = 0x43ed76; continue;
 }
 0x43ed76 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43ed7f; continue;
 }
 0x43ed7a => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x43ed7f; continue;
 }
 0x43ed7f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43f05f; continue; }
  pc = 0x43ed87; continue;
 }
 0x43ed87 => {
  { let v: u32 = cpu.r32(0x50b4b8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  { let v = 0x47u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x6u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xffffffe8u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffau32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43edb6); f_0043f2b0(cpu);
  { let v: u32 = cpu.r32(0x50b4b8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x13u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v = 0x320u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffffe8u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffbu32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43edec); f_0043f4c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x43edf8); f_00439e20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43ee01); f_00439be0(cpu);
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffff8u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x632cu32; cpu.push(v); }
  { let v = 0xffffu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x43efa1; continue;
 }
 0x43ee2b => {
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.eax = v; }
  { let v = 0x52u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x6u32); cpu.ecx = v; }
  { let v = 0x14u32; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffdu32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffau32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43ee53); f_0043f2b0(cpu);
  { let v: u32 = cpu.r32(0x50b4b8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffecu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x6u32); cpu.edx = v; }
  { let v = 0x42u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffau32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43ee86); f_0043f2b0(cpu);
  { let v: u32 = cpu.r32(0x50b4b8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { let v = 0xc800u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffcu32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffau32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43eeba); f_0043f4c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  pc = 0x43f05f; continue;
 }
 0x43eec2 => {
  { let v: u32 = 0x4fa524u32; cpu.ebp = v; }
  { let v: u32 = 0x50b4d4u32; cpu.eax = v; }
  pc = 0x43eecc; continue;
 }
 0x43eecc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43eef5; continue; }
  pc = 0x43eed7; continue;
 }
 0x43eed7 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x43eef1; continue; }
  pc = 0x43eedb; continue;
 }
 0x43eedb => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43eef5; continue; }
  pc = 0x43eee7; continue;
 }
 0x43eee7 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x2u32); cpu.ebp = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x43eecc; continue; }
  pc = 0x43eef1; continue;
 }
 0x43eef1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43eefa; continue;
 }
 0x43eef5 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x43eefa; continue;
 }
 0x43eefa => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43f05f; continue; }
  pc = 0x43ef02; continue;
 }
 0x43ef02 => {
  { let v: u32 = cpu.r32(0x50b4b8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffau32); cpu.eax = v; }
  { let v = 0x42u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x6u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffeu32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffau32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43ef31); f_0043f2b0(cpu);
  { let v: u32 = cpu.r32(0x50b4b8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffau32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x6u32); cpu.edx = v; }
  { let v = 0x13u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffeu32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffau32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43ef64); f_0043f4c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x43ef70); f_00439e20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43ef79); f_00439be0(cpu);
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffbu32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffbu32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x632cu32; cpu.push(v); }
  { let v = 0xffffu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x43efa1; continue;
 }
 0x43efa1 => {
  { let v = 0x50b4d4u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x43efad); f_00439e20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43efb6); f_00439610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  pc = 0x43f05f; continue;
 }
 0x43efbe => {
  { let v: u32 = cpu.r32(0x50b4bcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f032; continue; }
  pc = 0x43efc7; continue;
 }
 0x43efc7 => {
  { let v: u32 = cpu.r32(0x50b4b8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffcu32); cpu.ecx = v; }
  { let v = 0x52u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffcu32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffau32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43eff7); f_0043f2b0(cpu);
  { let v: u32 = cpu.r32(0x50b4b8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffcu32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v = 0x6000u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffcu32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffau32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f02d); f_0043f4c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  pc = 0x43f05f; continue;
 }
 0x43f032 => {
  { let v: u32 = cpu.r32(0x50b2c8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b2c4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b2c0u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b2bcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x6u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x10u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffau32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f05c); f_0043f430(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x43f05f; continue;
 }
 0x43f05f => {
  { let v: u32 = cpu.r32(0x50b4ccu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b4c8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b4c4u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43f07c); f_0043e0a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f09a; continue; }
  pc = 0x43f083; continue;
 }
 0x43f083 => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0x397u32; cpu.push(v); }
  { let v = 0x4c46a4u32; cpu.push(v); }
  cpu.push(0x43f097); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43f09a; continue;
 }
 0x43f09a => {
  { let v: u32 = cpu.r32(0x50b4d0u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x43f0b1; continue; }
  pc = 0x43f0a4; continue;
 }
 0x43f0a4 => {
  { cpu.sub32(cpu.eax, 0x1388u32); }
  if (cpu.sf == cpu.of) { pc = 0x43f0b1; continue; }
  pc = 0x43f0ab; continue;
 }
 0x43f0ab => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b4d0u32, v); }
  pc = 0x43f0b1; continue;
 }
 0x43f0b1 => {
  { let v: u32 = cpu.r32(0x50b4c4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x43f0c8; continue; }
  pc = 0x43f0bb; continue;
 }
 0x43f0bb => {
  { cpu.sub32(cpu.eax, 0xc350u32); }
  if (cpu.sf == cpu.of) { pc = 0x43f0c8; continue; }
  pc = 0x43f0c2; continue;
 }
 0x43f0c2 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b4c4u32, v); }
  pc = 0x43f0c8; continue;
 }
 0x43f0c8 => {
  { let v: u32 = cpu.r32(0x50b4c8u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x43f0df; continue; }
  pc = 0x43f0d2; continue;
 }
 0x43f0d2 => {
  { cpu.sub32(cpu.eax, 0x1388u32); }
  if (cpu.sf == cpu.of) { pc = 0x43f0df; continue; }
  pc = 0x43f0d9; continue;
 }
 0x43f0d9 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b4c8u32, v); }
  pc = 0x43f0df; continue;
 }
 0x43f0df => {
  { let v: u32 = cpu.r32(0x50b4ccu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x43f0f6; continue; }
  pc = 0x43f0e9; continue;
 }
 0x43f0e9 => {
  { cpu.sub32(cpu.eax, 0x1388u32); }
  if (cpu.sf == cpu.of) { pc = 0x43f0f6; continue; }
  pc = 0x43f0f0; continue;
 }
 0x43f0f0 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b4ccu32, v); }
  pc = 0x43f0f6; continue;
 }
 0x43f0f6 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043f130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43f130); }
 let mut pc: u32 = 0x43f130;
 loop { match pc {
 0x43f130 => {
  { let v: u32 = cpu.r32(0x50b2b0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f13c; continue; }
  pc = 0x43f139; continue;
 }
 0x43f139 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f13c => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43f143); f_0043e530(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f164; continue; }
  pc = 0x43f14a; continue;
 }
 0x43f14a => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = 0x4c46d0u32; cpu.push(v); }
  cpu.push(0x43f15e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f164 => {
  { let v: u8 = cpu.r8(0x50b4c0u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x0u32; cpu.w32(0x50b2b0u32, v); }
  { cpu.sub8((cpu.eax as u8), 0x3u8); }
  if !cpu.zf { pc = 0x43f1b5; continue; }
  pc = 0x43f177; continue;
 }
 0x43f177 => {
  { let v: u32 = cpu.r32(0x50b554u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x43f1b5; continue; }
  pc = 0x43f181; continue;
 }
 0x43f181 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x41u32; cpu.push(v); }
  cpu.push(0x43f189); f_004402a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.push(0x43f191); f_00419a40(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43f197); f_0043f6e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f1b5; continue; }
  pc = 0x43f19e; continue;
 }
 0x43f19e => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0x424u32; cpu.push(v); }
  { let v = 0x4c18ccu32; cpu.push(v); }
  cpu.push(0x43f1b2); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43f1b5; continue;
 }
 0x43f1b5 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x50b558u32; cpu.eax = v; }
  pc = 0x43f1bc; continue;
 }
 0x43f1bc => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x43f1d4; continue; }
  pc = 0x43f1c1; continue;
 }
 0x43f1c1 => {
  { let v: u32 = cpu.eax.wrapping_add(0x98u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x50b850u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43f1bc; continue; }
  pc = 0x43f1ce; continue;
 }
 0x43f1ce => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f1d4 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x50b558u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x50b5eeu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50b5edu32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50b5ecu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b5e8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b5e4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b5e0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b5dcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x50b55cu32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43f224); f_0043e740(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f245; continue; }
  pc = 0x43f22b; continue;
 }
 0x43f22b => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0x447u32; cpu.push(v); }
  { let v = 0x4c46b8u32; cpu.push(v); }
  cpu.push(0x43f23f); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f245 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043f250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43f250); }
 let mut pc: u32 = 0x43f250;
 loop { match pc {
 0x43f250 => {
  { let v: u32 = cpu.r32(0x50b2b0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43f288; continue; }
  pc = 0x43f259; continue;
 }
 0x43f259 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43f260); f_0043e530(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f27e; continue; }
  pc = 0x43f267; continue;
 }
 0x43f267 => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0x472u32; cpu.push(v); }
  { let v = 0x4c46d0u32; cpu.push(v); }
  cpu.push(0x43f27b); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x43f27e; continue;
 }
 0x43f27e => {
  { let v: u32 = 0x0u32; cpu.w32(0x50b2b0u32, v); }
  pc = 0x43f288; continue;
 }
 0x43f288 => {
  { let v: u32 = 0x50b558u32; cpu.eax = v; }
  pc = 0x43f28d; continue;
 }
 0x43f28d => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x98u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x50b850u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x43f28d; continue; }
  pc = 0x43f29f; continue;
 }
 0x43f29f => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043f2b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43f2b0); }
 let mut pc: u32 = 0x43f2b0;
 loop { match pc {
 0x43f2b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f2b9); f_00461e70(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x43f32c; continue; }
  pc = 0x43f2bc; continue;
 }
 0x43f2bc => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x43f2e0; continue; }
  pc = 0x43f2bf; continue;
 }
 0x43f2bf => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0x4c0u32; cpu.push(v); }
  { let v = 0x4c46e0u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43f2d8); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43f37b; continue;
 }
 0x43f2e0 => {
  { let v: u32 = cpu.r8(0x20u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffffbeu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x17u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43f37b; continue; }
  pc = 0x43f2f0; continue;
 }
 0x43f2f0 => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x43f3e0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x43f3c4u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x43f2ff => {
  { let v: u32 = 0x7c00u32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f308 => {
  { let v: u32 = 0x3e0u32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f311 => {
  { let v: u32 = 0x3ffu32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f31a => {
  { let v: u32 = 0x7fe0u32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f323 => {
  { let v: u32 = 0x7c1fu32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f32c => {
  { let v: u32 = cpu.r8(0x20u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffffbeu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x17u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43f37b; continue; }
  pc = 0x43f338; continue;
 }
 0x43f338 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x43f414u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x43f3f8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x43f347 => {
  { let v: u32 = 0xf800u32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f350 => {
  { let v: u32 = 0x7e0u32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f359 => {
  { let v: u32 = 0x1fu32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f362 => {
  { let v: u32 = 0x7ffu32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f36b => {
  { let v: u32 = 0xffe0u32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f374 => {
  { let v: u32 = 0xf81fu32; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f37b; continue;
 }
 0x43f37b => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43f382); f_00461e90(cpu);
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u16 = cpu.r16(0x20u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x43f3a4; continue;
 }
 0x43f3a4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x43f3a9; continue;
 }
 0x43f3a9 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & (cpu.edx as u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x43f3a9; continue; }
  pc = 0x43f3b8; continue;
 }
 0x43f3b8 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x43f3a4; continue; }
  pc = 0x43f3c0; continue;
 }
 0x43f3c0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043f430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43f430); }
 let mut pc: u32 = 0x43f430;
 loop { match pc {
 0x43f430 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f43a); f_00461e70(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x43f467; continue; }
  pc = 0x43f43d; continue;
 }
 0x43f43d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x43f45e; continue; }
  pc = 0x43f440; continue;
 }
 0x43f440 => {
  { let v = 0x4c4654u32; cpu.push(v); }
  { let v = 0x512u32; cpu.push(v); }
  { let v = 0x4c46e0u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43f459); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x43f46e; continue;
 }
 0x43f45e => {
  { let v: u32 = 0xfbdeu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f46e; continue;
 }
 0x43f467 => {
  { let v: u32 = 0xf7deu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x43f46e; continue;
 }
 0x43f46e => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43f475); f_00461e90(cpu);
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x43f497; continue;
 }
 0x43f497 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x43f49c; continue;
 }
 0x43f49c => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & (cpu.edx as u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shr16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x43f49c; continue; }
  pc = 0x43f4ae; continue;
 }
 0x43f4ae => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x43f497; continue; }
  pc = 0x43f4b6; continue;
 }
 0x43f4b6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043f4c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43f4c0); }
 let mut pc: u32 = 0x43f4c0;
 loop { match pc {
 0x43f4c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43f4cb); f_00461e90(cpu);
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x30u32.wrapping_add(cpu.esp)); cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.ecx = v; }
  if (cpu.cf || cpu.zf) { pc = 0x43f511; continue; }
  pc = 0x43f500; continue;
 }
 0x43f500 => {
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.edx = v; }
  pc = 0x43f504; continue;
 }
 0x43f504 => {
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x43f504; continue; }
  pc = 0x43f511; continue;
 }
 0x43f511 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x43f518); f_00461e90(cpu);
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x43f52b; continue;
 }
 0x43f52b => {
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.add32(cpu.edi, cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x43f52b; continue; }
  pc = 0x43f537; continue;
 }
 0x43f537 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043f540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43f540); }
 let mut pc: u32 = 0x43f540;
 loop { match pc {
 0x43f540 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43f551); f_004389e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f574; continue; }
  pc = 0x43f558; continue;
 }
 0x43f558 => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0x9cu32; cpu.push(v); }
  { let v = 0x4c0548u32; cpu.push(v); }
  cpu.push(0x43f56c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f574 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43f583); f_00438b90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f5a6; continue; }
  pc = 0x43f58a; continue;
 }
 0x43f58a => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0xa8u32; cpu.push(v); }
  { let v = 0x4c0538u32; cpu.push(v); }
  cpu.push(0x43f59e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f5a6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7530u32); }
  if cpu.cf { pc = 0x43f5c4; continue; }
  pc = 0x43f5b1; continue;
 }
 0x43f5b1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4708u32; cpu.push(v); }
  cpu.push(0x43f5bc); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f5c4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = 0x4c46f4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x43f5d5); f_0044af30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f5f8; continue; }
  pc = 0x43f5dc; continue;
 }
 0x43f5dc => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0xb8u32; cpu.push(v); }
  { let v = 0x4bf090u32; cpu.push(v); }
  cpu.push(0x43f5f0); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f5f8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.eax.wrapping_mul(2))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43f617); f_00438bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f63a; continue; }
  pc = 0x43f61e; continue;
 }
 0x43f61e => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0xc2u32; cpu.push(v); }
  { let v = 0x4c0510u32; cpu.push(v); }
  cpu.push(0x43f632); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f63a => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43f65b); f_00438e30(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x43f668); f_004041c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f68b; continue; }
  pc = 0x43f66f; continue;
 }
 0x43f66f => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0xd2u32; cpu.push(v); }
  { let v = 0x4c04d4u32; cpu.push(v); }
  cpu.push(0x43f683); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f68b => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043f6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43f6a0); }
 let mut pc: u32 = 0x43f6a0;
 loop { match pc {
 0x43f6a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43f6aa); f_0044b070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f6cb; continue; }
  pc = 0x43f6b1; continue;
 }
 0x43f6b1 => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0xedu32; cpu.push(v); }
  { let v = 0x4bfbe8u32; cpu.push(v); }
  cpu.push(0x43f6c5); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f6cb => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043f6e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43f6e0); }
 let mut pc: u32 = 0x43f6e0;
 loop { match pc {
 0x43f6e0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x80u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x43fb65; continue; }
  pc = 0x43f6f9; continue;
 }
 0x43f6f9 => {
  { cpu.sub32(cpu.edi, 0x64u32); }
  if (cpu.sf == cpu.of) { pc = 0x43fb65; continue; }
  pc = 0x43f702; continue;
 }
 0x43f702 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 1u32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50de50u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f72c; continue; }
  pc = 0x43f718; continue;
 }
 0x43f718 => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0x114u32; cpu.push(v); }
  { let v = 0x4c486cu32; cpu.push(v); }
  pc = 0x43fb74; continue;
 }
 0x43f72c => {
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43f742); f_0043fc10(cpu);
  cpu.push(0x43f747); f_0043fc70(cpu);
  pc = 0x43f74d; continue;
 }
 0x43f749 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x43f74d; continue;
 }
 0x43f74d => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f758); f_00440200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43f967; continue; }
  pc = 0x43f763; continue;
 }
 0x43f763 => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffffddu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x59u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43f8f6; continue; }
  pc = 0x43f77f; continue;
 }
 0x43f77f => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x43fbb4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x43fb90u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x43f78e => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f799); f_00440130(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43f999; continue; }
  pc = 0x43f7a4; continue;
 }
 0x43f7a4 => {
  pc = 0x43f94b; continue;
 }
 0x43f7a9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f7c7); f_0043ff00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43f9cb; continue; }
  pc = 0x43f7d2; continue;
 }
 0x43f7d2 => {
  { let v: u32 = 0x4c4868u32; cpu.esi = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  pc = 0x43f7db; continue;
 }
 0x43f7db => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43f803; continue; }
  pc = 0x43f7e5; continue;
 }
 0x43f7e5 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x43f7ff; continue; }
  pc = 0x43f7e9; continue;
 }
 0x43f7e9 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x43f803; continue; }
  pc = 0x43f7f5; continue;
 }
 0x43f7f5 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x43f7db; continue; }
  pc = 0x43f7ff; continue;
 }
 0x43f7ff => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x43f808; continue;
 }
 0x43f803 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x43f808; continue;
 }
 0x43f808 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x43f94b; continue; }
  pc = 0x43f810; continue;
 }
 0x43f810 => {
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x43f94b; continue;
 }
 0x43f819 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f837); f_0043ff00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43f9fd; continue; }
  pc = 0x43f842; continue;
 }
 0x43f842 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f84d); f_0043fc90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fa2f; continue; }
  pc = 0x43f858; continue;
 }
 0x43f858 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43f867); f_00444820(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fa61; continue; }
  pc = 0x43f872; continue;
 }
 0x43f872 => {
  { cpu.sub8((cpu.ebx as u8), 0x26u8); }
  if cpu.zf { pc = 0x43f897; continue; }
  pc = 0x43f877; continue;
 }
 0x43f877 => {
  { cpu.sub8((cpu.ebx as u8), 0x3eu8); }
  if cpu.zf { pc = 0x43f88e; continue; }
  pc = 0x43f87c; continue;
 }
 0x43f87c => {
  { cpu.sub8((cpu.ebx as u8), 0x7cu8); }
  if !cpu.zf { pc = 0x43f94b; continue; }
  pc = 0x43f885; continue;
 }
 0x43f885 => {
  { let v: u32 = cpu.ebp | cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x43f94b; continue;
 }
 0x43f88e => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x43f94b; continue;
 }
 0x43f897 => {
  { let v: u32 = cpu.ebp & cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x43f94b; continue;
 }
 0x43f8a0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.ebp, 0x1u32); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x43f94b; continue;
 }
 0x43f8b8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x43f94b; continue;
 }
 0x43f8cb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43f8e9); f_0043ff00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fa98; continue; }
  pc = 0x43f8f4; continue;
 }
 0x43f8f4 => {
  pc = 0x43f94b; continue;
 }
 0x43f8f6 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f90b); f_0043ff00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43faca; continue; }
  pc = 0x43f916; continue;
 }
 0x43f916 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f921); f_0043fc90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fafc; continue; }
  pc = 0x43f92c; continue;
 }
 0x43f92c => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x43f94b; continue; }
  pc = 0x43f930; continue;
 }
 0x43f930 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43f940); f_00442de0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fb2e; continue; }
  pc = 0x43f94b; continue;
 }
 0x43f94b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43f749; continue; }
  pc = 0x43f957; continue;
 }
 0x43f957 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f967 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f977); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4850u32; cpu.push(v); }
  cpu.push(0x43f989); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f999 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f9a9); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4834u32; cpu.push(v); }
  cpu.push(0x43f9bb); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f9cb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43f9db); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4818u32; cpu.push(v); }
  cpu.push(0x43f9ed); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43f9fd => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43fa0d); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c4800u32; cpu.push(v); }
  cpu.push(0x43fa1f); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fa2f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43fa3f); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4c47e4u32; cpu.push(v); }
  cpu.push(0x43fa51); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fa61 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43fa71); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4c47b4u32; cpu.push(v); }
  cpu.push(0x43fa88); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fa98 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43faa8); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4c479cu32; cpu.push(v); }
  cpu.push(0x43faba); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43faca => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43fada); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4c4800u32; cpu.push(v); }
  cpu.push(0x43faec); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fafc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43fb0c); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4c4780u32; cpu.push(v); }
  cpu.push(0x43fb1e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fb2e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x43fb3e); f_004401a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4c4760u32; cpu.push(v); }
  cpu.push(0x43fb55); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fb65 => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0x10fu32; cpu.push(v); }
  { let v = 0x4c4750u32; cpu.push(v); }
  pc = 0x43fb74; continue;
 }
 0x43fb74 => {
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x43fb7e); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043fc10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43fc10); }
 let mut pc: u32 = 0x43fc10;
 loop { match pc {
 0x43fc10 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x15u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = 0x50bea0u32; cpu.edi = v; }
  { let v: u32 = 0x50b8c0u32; cpu.edx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x15u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = 0x50bef8u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  pc = 0x43fc35; continue;
 }
 0x43fc35 => {
  { let v: u32 = 0x4c4884u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x64u32); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x50bca8u32); }
  { cpu.movs(1, true); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x43fc35; continue; }
  pc = 0x43fc62; continue;
 }
 0x43fc62 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043fc70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43fc70); }
 let mut pc: u32 = 0x43fc70;
 loop { match pc {
 0x43fc70 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1cu32; cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = 0x50b850u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043fc90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43fc90); }
 let mut pc: u32 = 0x43fc90;
 loop { match pc {
 0x43fc90 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x7cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x43fef2; continue; }
  pc = 0x43fca6; continue;
 }
 0x43fca6 => {
  { cpu.sub32(cpu.edi, 0x64u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43fef2; continue; }
  pc = 0x43fcaf; continue;
 }
 0x43fcaf => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 1u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50de50u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fef2; continue; }
  pc = 0x43fcc9; continue;
 }
 0x43fcc9 => {
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x43fce5); f_0043fc10(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x43fced; continue;
 }
 0x43fced => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x43fef2; continue; }
  pc = 0x43fcff; continue;
 }
 0x43fcff => {
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x43fd11); f_00440200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fe68; continue; }
  pc = 0x43fd1c; continue;
 }
 0x43fd1c => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))), 0x29u8); }
  if !cpu.zf { pc = 0x43fd31; continue; }
  pc = 0x43fd2c; continue;
 }
 0x43fd2c => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x43fd31; continue;
 }
 0x43fd31 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))), 0x3bu8); }
  if !cpu.zf { pc = 0x43fd49; continue; }
  pc = 0x43fd37; continue;
 }
 0x43fd37 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x43fe42; continue;
 }
 0x43fd49 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x43fd65); f_0043ff00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fe89; continue; }
  pc = 0x43fd70; continue;
 }
 0x43fd70 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x43fdbc; continue; }
  pc = 0x43fd7c; continue;
 }
 0x43fd7c => {
  { cpu.sub8((cpu.eax as u8), 0x5fu8); }
  if !cpu.zf { pc = 0x43fdbc; continue; }
  pc = 0x43fd80; continue;
 }
 0x43fd80 => {
  { let v: u8 = cpu.r8(0x25u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x41u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1bu8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43feb7; continue; }
  pc = 0x43fd8e; continue;
 }
 0x43fd8e => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if (cpu.sf != cpu.of) { pc = 0x43feb7; continue; }
  pc = 0x43fd96; continue;
 }
 0x43fd96 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xffffu32; cpu.edx = v; }
  { cpu.sub16((cpu.esi as u16), 0x14u16); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50bea0u32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  if cpu.zf { pc = 0x43fea0; continue; }
  pc = 0x43fdb2; continue;
 }
 0x43fdb2 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x43fe42; continue;
 }
 0x43fdbc => {
  { cpu.sub8((cpu.eax as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x43fdc8; continue; }
  pc = 0x43fdc0; continue;
 }
 0x43fdc0 => {
  { cpu.sub8((cpu.eax as u8), 0x3bu8); }
  if cpu.zf { pc = 0x43fdc8; continue; }
  pc = 0x43fdc4; continue;
 }
 0x43fdc4 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x43fdd0; continue; }
  pc = 0x43fdc8; continue;
 }
 0x43fdc8 => {
  { cpu.sub8((cpu.eax as u8), 0x2du8); }
  if !cpu.zf { pc = 0x43fdfa; continue; }
  pc = 0x43fdcc; continue;
 }
 0x43fdcc => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x43fdfa; continue; }
  pc = 0x43fdd0; continue;
 }
 0x43fdd0 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x5256c4u32); cpu.push(0x43fddb); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx & 0xffffu32; cpu.ecx = v; }
  { cpu.sub16((cpu.ebp as u16), 0x14u16); }
  { let v: u32 = cpu.eax; cpu.w32(0x50bef8u32.wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  if cpu.zf { pc = 0x43fece; continue; }
  pc = 0x43fdf7; continue;
 }
 0x43fdf7 => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  pc = 0x43fe42; continue;
 }
 0x43fdfa => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x50b8c0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub16((cpu.ebx as u16), 0xau16); }
  { cpu.movs(1, true); }
  if cpu.zf { pc = 0x43fee5; continue; }
  pc = 0x43fe39; continue;
 }
 0x43fe39 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x43fe42; continue;
 }
 0x43fe42 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43fced; continue; }
  pc = 0x43fe4e; continue;
 }
 0x43fe4e => {
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fe68 => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0x230u32; cpu.push(v); }
  { let v = 0x4c48e8u32; cpu.push(v); }
  cpu.push(0x43fe7c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fe89 => {
  { let v = 0x4c48d8u32; cpu.push(v); }
  cpu.push(0x43fe93); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fea0 => {
  { let v = 0x4c48c4u32; cpu.push(v); }
  cpu.push(0x43feaa); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43feb7 => {
  { let v = 0x4c48b0u32; cpu.push(v); }
  cpu.push(0x43fec1); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fece => {
  { let v = 0x4c489cu32; cpu.push(v); }
  cpu.push(0x43fed8); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x43fee5 => {
  { let v = 0x4c4888u32; cpu.push(v); }
  cpu.push(0x43feef); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x43fef2; continue;
 }
 0x43fef2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x7cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0043ff00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x43ff00); }
 let mut pc: u32 = 0x43ff00;
 loop { match pc {
 0x43ff00 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x6cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x440097; continue; }
  pc = 0x43ff1b; continue;
 }
 0x43ff1b => {
  { cpu.sub32(cpu.eax, 0x64u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x440097; continue; }
  pc = 0x43ff24; continue;
 }
 0x43ff24 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ebp = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 1u32); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x50de50u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x440097; continue; }
  pc = 0x43ff3a; continue;
 }
 0x43ff3a => {
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.ebx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x43ffa6; continue;
 }
 0x43ffa6 => {
  { cpu.sub8((cpu.ebx as u8), 0x64u8); }
  if cpu.zf { pc = 0x440097; continue; }
  pc = 0x43ffaf; continue;
 }
 0x43ffaf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440097; continue; }
  pc = 0x43ffbf; continue;
 }
 0x43ffbf => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff7u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440041; continue; }
  pc = 0x43ffd3; continue;
 }
 0x43ffd3 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4400ccu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4400a4u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x43ffe2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fff6; continue; }
  pc = 0x43ffea; continue;
 }
 0x43ffea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x44004a; continue;
 }
 0x43fff6 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44004a; continue;
 }
 0x44000f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x440041; continue; }
  pc = 0x440017; continue;
 }
 0x440017 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x440027 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x44004d; continue; }
  pc = 0x440033; continue;
 }
 0x440033 => {
  pc = 0x44004a; continue;
 }
 0x440035 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x44004a; continue; }
  pc = 0x440041; continue;
 }
 0x440041 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.ebx as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x44004a; continue;
 }
 0x44004a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x44004d => {
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43ffa6; continue; }
  pc = 0x44005c; continue;
 }
 0x44005c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440097 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440000); }
 let mut pc: u32 = 0x440000;
 loop { match pc {
 0x43ffa6 => {
  { cpu.sub8((cpu.ebx as u8), 0x64u8); }
  if cpu.zf { pc = 0x440097; continue; }
  pc = 0x43ffaf; continue;
 }
 0x43ffaf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440097; continue; }
  pc = 0x43ffbf; continue;
 }
 0x43ffbf => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff7u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440041; continue; }
  pc = 0x43ffd3; continue;
 }
 0x43ffd3 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4400ccu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4400a4u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x43ffe2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fff6; continue; }
  pc = 0x43ffea; continue;
 }
 0x43ffea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x44004a; continue;
 }
 0x43fff6 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44004a; continue;
 }
 0x440000 => {
  { let v: u8 = cpu.adc8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = ((cpu.ebx >> 8) as u8).wrapping_add((cpu.eax as u8)); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x8b3beb07u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x8b3beb07u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8) & 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x440041; continue; }
  pc = 0x440017; continue;
 }
 0x44000f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x440041; continue; }
  pc = 0x440017; continue;
 }
 0x440017 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x440027 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x44004d; continue; }
  pc = 0x440033; continue;
 }
 0x440033 => {
  pc = 0x44004a; continue;
 }
 0x440035 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x44004a; continue; }
  pc = 0x440041; continue;
 }
 0x440041 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.ebx as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x44004a; continue;
 }
 0x44004a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x44004d => {
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43ffa6; continue; }
  pc = 0x44005c; continue;
 }
 0x44005c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440097 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440007(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440007); }
 let mut pc: u32 = 0x440007;
 loop { match pc {
 0x43ffa6 => {
  { cpu.sub8((cpu.ebx as u8), 0x64u8); }
  if cpu.zf { pc = 0x440097; continue; }
  pc = 0x43ffaf; continue;
 }
 0x43ffaf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440097; continue; }
  pc = 0x43ffbf; continue;
 }
 0x43ffbf => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff7u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440041; continue; }
  pc = 0x43ffd3; continue;
 }
 0x43ffd3 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4400ccu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4400a4u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x43ffe2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fff6; continue; }
  pc = 0x43ffea; continue;
 }
 0x43ffea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x44004a; continue;
 }
 0x43fff6 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44004a; continue;
 }
 0x440007 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44004a; continue;
 }
 0x44000f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x440041; continue; }
  pc = 0x440017; continue;
 }
 0x440017 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x440027 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x44004d; continue; }
  pc = 0x440033; continue;
 }
 0x440033 => {
  pc = 0x44004a; continue;
 }
 0x440035 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x44004a; continue; }
  pc = 0x440041; continue;
 }
 0x440041 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.ebx as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x44004a; continue;
 }
 0x44004a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x44004d => {
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43ffa6; continue; }
  pc = 0x44005c; continue;
 }
 0x44005c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440097 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440020); }
 let mut pc: u32 = 0x440020;
 loop { match pc {
 0x43ffa6 => {
  { cpu.sub8((cpu.ebx as u8), 0x64u8); }
  if cpu.zf { pc = 0x440097; continue; }
  pc = 0x43ffaf; continue;
 }
 0x43ffaf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440097; continue; }
  pc = 0x43ffbf; continue;
 }
 0x43ffbf => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff7u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440041; continue; }
  pc = 0x43ffd3; continue;
 }
 0x43ffd3 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4400ccu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4400a4u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x43ffe2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fff6; continue; }
  pc = 0x43ffea; continue;
 }
 0x43ffea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x44004a; continue;
 }
 0x43fff6 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44004a; continue;
 }
 0x44000f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x440041; continue; }
  pc = 0x440017; continue;
 }
 0x440017 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x440020 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x8b26eb07u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x8b26eb07u32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = 0x2bu16; cpu.w16(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x1a750039u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x1a750039u32.wrapping_add(cpu.ebx), v); }
  pc = 0x440033; continue;
 }
 0x440027 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x44004d; continue; }
  pc = 0x440033; continue;
 }
 0x440033 => {
  pc = 0x44004a; continue;
 }
 0x440035 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x44004a; continue; }
  pc = 0x440041; continue;
 }
 0x440041 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.ebx as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x44004a; continue;
 }
 0x44004a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x44004d => {
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43ffa6; continue; }
  pc = 0x44005c; continue;
 }
 0x44005c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440097 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440024(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440024); }
 let mut pc: u32 = 0x440024;
 loop { match pc {
 0x43ffa6 => {
  { cpu.sub8((cpu.ebx as u8), 0x64u8); }
  if cpu.zf { pc = 0x440097; continue; }
  pc = 0x43ffaf; continue;
 }
 0x43ffaf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440097; continue; }
  pc = 0x43ffbf; continue;
 }
 0x43ffbf => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff7u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440041; continue; }
  pc = 0x43ffd3; continue;
 }
 0x43ffd3 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4400ccu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4400a4u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x43ffe2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fff6; continue; }
  pc = 0x43ffea; continue;
 }
 0x43ffea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x44004a; continue;
 }
 0x43fff6 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44004a; continue;
 }
 0x44000f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x440041; continue; }
  pc = 0x440017; continue;
 }
 0x440017 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x440024 => {
  { cpu.pop(); }
  pc = 0x44004d; continue;
 }
 0x440027 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x44004d; continue; }
  pc = 0x440033; continue;
 }
 0x440033 => {
  pc = 0x44004a; continue;
 }
 0x440035 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x44004a; continue; }
  pc = 0x440041; continue;
 }
 0x440041 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.ebx as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x44004a; continue;
 }
 0x44004a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x44004d => {
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43ffa6; continue; }
  pc = 0x44005c; continue;
 }
 0x44005c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440097 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044002a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44002a); }
 let mut pc: u32 = 0x44002a;
 loop { match pc {
 0x43ffa6 => {
  { cpu.sub8((cpu.ebx as u8), 0x64u8); }
  if cpu.zf { pc = 0x440097; continue; }
  pc = 0x43ffaf; continue;
 }
 0x43ffaf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440097; continue; }
  pc = 0x43ffbf; continue;
 }
 0x43ffbf => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff7u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440041; continue; }
  pc = 0x43ffd3; continue;
 }
 0x43ffd3 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4400ccu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4400a4u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x43ffe2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fff6; continue; }
  pc = 0x43ffea; continue;
 }
 0x43ffea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x44004a; continue;
 }
 0x43fff6 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44004a; continue;
 }
 0x44000f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x440041; continue; }
  pc = 0x440017; continue;
 }
 0x440017 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x440027 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x44004d; continue; }
  pc = 0x440033; continue;
 }
 0x44002a => {
  { let v: u16 = 0x2bu16; cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x44004d; continue; }
  pc = 0x440033; continue;
 }
 0x440033 => {
  pc = 0x44004a; continue;
 }
 0x440035 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x44004a; continue; }
  pc = 0x440041; continue;
 }
 0x440041 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.ebx as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x44004a; continue;
 }
 0x44004a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x44004d => {
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43ffa6; continue; }
  pc = 0x44005c; continue;
 }
 0x44005c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440097 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440042(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440042); }
 let mut pc: u32 = 0x440042;
 loop { match pc {
 0x43ffa6 => {
  { cpu.sub8((cpu.ebx as u8), 0x64u8); }
  if cpu.zf { pc = 0x440097; continue; }
  pc = 0x43ffaf; continue;
 }
 0x43ffaf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440097; continue; }
  pc = 0x43ffbf; continue;
 }
 0x43ffbf => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff7u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440041; continue; }
  pc = 0x43ffd3; continue;
 }
 0x43ffd3 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4400ccu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4400a4u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x43ffe2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fff6; continue; }
  pc = 0x43ffea; continue;
 }
 0x43ffea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x44004a; continue;
 }
 0x43fff6 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44004a; continue;
 }
 0x44000f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x440041; continue; }
  pc = 0x440017; continue;
 }
 0x440017 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x440027 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x44004d; continue; }
  pc = 0x440033; continue;
 }
 0x440033 => {
  pc = 0x44004a; continue;
 }
 0x440035 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x44004a; continue; }
  pc = 0x440041; continue;
 }
 0x440041 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.ebx as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x44004a; continue;
 }
 0x440042 => {
  { let v: u32 = 0x88c3fed3u32; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x14u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x44004a; continue;
 }
 0x44004a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x44004d => {
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43ffa6; continue; }
  pc = 0x44005c; continue;
 }
 0x44005c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440097 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440049(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440049); }
 let mut pc: u32 = 0x440049;
 loop { match pc {
 0x43ffa6 => {
  { cpu.sub8((cpu.ebx as u8), 0x64u8); }
  if cpu.zf { pc = 0x440097; continue; }
  pc = 0x43ffaf; continue;
 }
 0x43ffaf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440097; continue; }
  pc = 0x43ffbf; continue;
 }
 0x43ffbf => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff7u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440041; continue; }
  pc = 0x43ffd3; continue;
 }
 0x43ffd3 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4400ccu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x4400a4u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x43ffe2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x43fff6; continue; }
  pc = 0x43ffea; continue;
 }
 0x43ffea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x44004a; continue;
 }
 0x43fff6 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44004a; continue;
 }
 0x44000f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x440041; continue; }
  pc = 0x440017; continue;
 }
 0x440017 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x440027 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x44004d; continue; }
  pc = 0x440033; continue;
 }
 0x440033 => {
  pc = 0x44004a; continue;
 }
 0x440035 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x44004a; continue; }
  pc = 0x440041; continue;
 }
 0x440041 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.ebx as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x44004a; continue;
 }
 0x440049 => {
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x40u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x44004a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x44004d; continue;
 }
 0x44004d => {
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x43ffa6; continue; }
  pc = 0x44005c; continue;
 }
 0x44005c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440097 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440065(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440065); }
 let mut pc: u32 = 0x440065;
 loop { match pc {
 0x440065 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x14u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.shl8((cpu.edx as u8), 174u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440070); }
 let mut pc: u32 = 0x440070;
 loop { match pc {
 0x440070 => {
  { let v: u32 = cpu.shr32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 1u32); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.cf = true; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044007f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44007f); }
 let mut pc: u32 = 0x44007f;
 loop { match pc {
 0x44007f => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440080); }
 let mut pc: u32 = 0x440080;
 loop { match pc {
 0x440080 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8((cpu.ecx as u8), (cpu.eax as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.call(0x8be9f38b); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004400a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4400a4); }
 let mut pc: u32 = 0x4400a4;
 loop { match pc {
 0x4400a4 => {
  cpu.unimplemented(0x4400a4, "Daa");
  { let v: u8 = cpu.r8(0xffffff97u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0xffffff97u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0xffffff97u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0xffffff97u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x35u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x35u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0xffffffe2u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0xffffffe2u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x4400b8, "Sldt");
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0xfu32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0xfu32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x41u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x41u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) | cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x9u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x6090905u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)) | cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.pop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_00440130(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004400c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4400c4); }
 let mut pc: u32 = 0x4400c4;
 loop { match pc {
 0x4400c4 => {
  cpu.unimplemented(0x4400c4, "Sldt");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) | cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x9u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x6090905u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)) | cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.pop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_00440130(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440130); }
 let mut pc: u32 = 0x440130;
 loop { match pc {
 0x440130 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x440194; continue; }
  pc = 0x44013b; continue;
 }
 0x44013b => {
  { cpu.sub32(cpu.eax, 0x64u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x440194; continue; }
  pc = 0x440140; continue;
 }
 0x440140 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 1u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x50de50u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x440194; continue; }
  pc = 0x440152; continue;
 }
 0x440152 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u8 = 0xau8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x44015d; continue;
 }
 0x44015d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440194; continue; }
  pc = 0x440169; continue;
 }
 0x440169 => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0xdu8); }
  if !cpu.zf { pc = 0x440184; continue; }
  pc = 0x440176; continue;
 }
 0x440176 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.ecx)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x440184; continue; }
  pc = 0x44017b; continue;
 }
 0x44017b => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x440187; continue;
 }
 0x440184 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x440187; continue;
 }
 0x440187 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { cpu.poll(); pc = 0x44015d; continue; }
  pc = 0x44018b; continue;
 }
 0x44018b => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440194 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004401a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4401a0); }
 let mut pc: u32 = 0x4401a0;
 loop { match pc {
 0x4401a0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  if cpu.zf { pc = 0x4401eb; continue; }
  pc = 0x4401b2; continue;
 }
 0x4401b2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  pc = 0x4401be; continue;
 }
 0x4401be => {
  { cpu.sub32(cpu.eax, cpu.r32(0x50de58u32.wrapping_add(cpu.ecx))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4401e6; continue; }
  pc = 0x4401c6; continue;
 }
 0x4401c6 => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))), 0xdu8); }
  if !cpu.zf { pc = 0x4401d4; continue; }
  pc = 0x4401d2; continue;
 }
 0x4401d2 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4401d4; continue;
 }
 0x4401d4 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x4401be; continue; }
  pc = 0x4401d9; continue;
 }
 0x4401d9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4401e6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4401eb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440200); }
 let mut pc: u32 = 0x440200;
 loop { match pc {
 0x440200 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x44026d; continue; }
  pc = 0x44020b; continue;
 }
 0x44020b => {
  { cpu.sub32(cpu.eax, 0x64u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44026d; continue; }
  pc = 0x440210; continue;
 }
 0x440210 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 1u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x50de50u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44026d; continue; }
  pc = 0x440222; continue;
 }
 0x440222 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  pc = 0x44022b; continue;
 }
 0x44022b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50de58u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44026d; continue; }
  pc = 0x440237; continue;
 }
 0x440237 => {
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffff7u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x17u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44025e; continue; }
  pc = 0x44024a; continue;
 }
 0x44024a => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x440284u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x440274u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x440259 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x440260; continue;
 }
 0x44025e => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x440260; continue;
 }
 0x440260 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if !cpu.zf { cpu.poll(); pc = 0x44022b; continue; }
  pc = 0x440264; continue;
 }
 0x440264 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44026d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004402a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4402a0); }
 let mut pc: u32 = 0x4402a0;
 loop { match pc {
 0x4402a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x41u32); cpu.eax = v; }
  if cpu.sf { pc = 0x4402c4; continue; }
  pc = 0x4402ae; continue;
 }
 0x4402ae => {
  { cpu.sub32(cpu.eax, 0x1au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4402c4; continue; }
  pc = 0x4402b3; continue;
 }
 0x4402b3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50bf70u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4402c4 => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = 0x4c48f8u32; cpu.push(v); }
  cpu.push(0x4402d8); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004402e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4402e0); }
 let mut pc: u32 = 0x4402e0;
 loop { match pc {
 0x4402e0 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x50bd10u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440300); }
 let mut pc: u32 = 0x440300;
 loop { match pc {
 0x440300 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x64u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4c4fe8u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x525600u32); cpu.push(0x440315); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x44033d; continue; }
  pc = 0x44031e; continue;
 }
 0x44031e => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0x46eu32; cpu.push(v); }
  { let v = 0x4c4fe0u32; cpu.push(v); }
  cpu.push(0x440332); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x64u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44033d => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x525604u32); cpu.push(0x440349); cpu.call(t);
  { let v: u32 = cpu.r32(0x525608u32); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x4c4fd8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44035a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f7cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440365); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440370); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4c4f60u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44037c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4c4f48u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440387); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4c4f30u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440397); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4c4f18u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4403a2); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4403ad); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f7cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4403b8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4403c3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4e88u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4403ce); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4403d9); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4e50u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4403e4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4e18u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4403ef); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4de0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4403fa); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4da8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440405); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4d70u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440410); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4d38u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44041b); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4d00u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440426); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440431); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4ca4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44043c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440447); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c98u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440452); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c88u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44045d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440468); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c80u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440473); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44047e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c6cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440489); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440494); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c34u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44049f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4404aa); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c80u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4404b5); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c28u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4404c0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c18u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4404cb); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4404d6); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4be8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4404e1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c80u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4404ec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4bdcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4404f7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4bccu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440502); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44050d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4b58u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440518); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440523); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c80u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44052e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4b4cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440539); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4b38u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440544); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44054f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4b18u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44055a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440565); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c80u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440570); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4b08u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44057b); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4af4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440586); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440591); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4ac8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44059c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4405a7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4a60u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4405b2); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4a48u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4405bd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4a30u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4405c8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4a2cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4405d3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c49ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4405de); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c49d4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4405e9); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c49bcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4405f4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4a2cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4405ff); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4994u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44060a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4984u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440615); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4a2cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440620); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4970u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44062b); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4958u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440636); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c493cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440641); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4938u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44064c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440657); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4c80u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440662); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c492cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44066d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c491cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440678); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4f78u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x440683); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4c4914u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x44068e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  let t = cpu.r32(0x5256b8u32); cpu.push(0x440697); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x64u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004406b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4406b0); }
 let mut pc: u32 = 0x4406b0;
 loop { match pc {
 0x4406b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x6du32; cpu.push(v); }
  { let v = 0x50b850u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4406c1); f_00438bf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4406e2; continue; }
  pc = 0x4406c8; continue;
 }
 0x4406c8 => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0x4ecu32; cpu.push(v); }
  { let v = 0x4bfcd8u32; cpu.push(v); }
  cpu.push(0x4406dc); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4406e2 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004406f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4406f0); }
 let mut pc: u32 = 0x4406f0;
 loop { match pc {
 0x4406f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x6du32; cpu.push(v); }
  { let v = 0x50b850u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x440701); f_00438bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440722; continue; }
  pc = 0x440708; continue;
 }
 0x440708 => {
  { let v = 0x4c471cu32; cpu.push(v); }
  { let v = 0x50bu32; cpu.push(v); }
  { let v = 0x4bfcd8u32; cpu.push(v); }
  cpu.push(0x44071c); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440722 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440730); }
 let mut pc: u32 = 0x440730;
 loop { match pc {
 0x440730 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440750); }
 let mut pc: u32 = 0x440750;
 loop { match pc {
 0x440750 => {
  { let v: u32 = cpu.r32(0x50befcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b850u32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440770); }
 let mut pc: u32 = 0x440770;
 loop { match pc {
 0x440770 => {
  { let v: u32 = cpu.r32(0x50befcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x440782); f_0043b180(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440790); }
 let mut pc: u32 = 0x440790;
 loop { match pc {
 0x440790 => {
  { let v: u32 = cpu.r32(0x50befcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4407a2); f_0043b1a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004407b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4407b0); }
 let mut pc: u32 = 0x4407b0;
 loop { match pc {
 0x4407b0 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4407bb); f_0043b160(cpu);
  { let v: u32 = cpu.r32(0x50befcu32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004407d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4407d0); }
 let mut pc: u32 = 0x4407d0;
 loop { match pc {
 0x4407d0 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0xabu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x4407e7); f_00463870(cpu);
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b850u32.wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440800); }
 let mut pc: u32 = 0x440800;
 loop { match pc {
 0x440800 => {
  { let v: u32 = cpu.r32(0x50b888u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b884u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b880u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b87cu32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b878u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b874u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b870u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b86cu32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b868u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b864u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b860u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b85cu32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b858u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b854u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b850u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4c5024u32; cpu.push(v); }
  cpu.push(0x44086e); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x40u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440880); }
 let mut pc: u32 = 0x440880;
 loop { match pc {
 0x440880 => {
  { let v = 0x50b8c0u32; cpu.push(v); }
  { let v = 0x4c505cu32; cpu.push(v); }
  cpu.push(0x44088f); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004408a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4408a0); }
 let mut pc: u32 = 0x4408a0;
 loop { match pc {
 0x4408a0 => {
  { let v = 0x50b8c0u32; cpu.push(v); }
  cpu.push(0x4408aa); f_0042c040(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004408b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4408b0); }
 let mut pc: u32 = 0x4408b0;
 loop { match pc {
 0x4408b0 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bf70u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004408d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4408d0); }
 let mut pc: u32 = 0x4408d0;
 loop { match pc {
 0x4408d0 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bf70u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004408f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4408f0); }
 let mut pc: u32 = 0x4408f0;
 loop { match pc {
 0x4408f0 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bf70u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440910); }
 let mut pc: u32 = 0x440910;
 loop { match pc {
 0x440910 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440930); }
 let mut pc: u32 = 0x440930;
 loop { match pc {
 0x440930 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440950); }
 let mut pc: u32 = 0x440950;
 loop { match pc {
 0x440950 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440970); }
 let mut pc: u32 = 0x440970;
 loop { match pc {
 0x440970 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bea4u32); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004409a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4409a0); }
 let mut pc: u32 = 0x4409a0;
 loop { match pc {
 0x4409a0 => {
  cpu.push(0x4409a5); f_0043b280(cpu);
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x4409ce; continue; }
  pc = 0x4409b4; continue;
 }
 0x4409b4 => {
  cpu.push(0x4409b9); f_0043b280(cpu);
  { let v: u32 = cpu.r32(0x50befcu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4409ce; continue; }
  pc = 0x4409c8; continue;
 }
 0x4409c8 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4409ce => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004409e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4409e0); }
 let mut pc: u32 = 0x4409e0;
 loop { match pc {
 0x4409e0 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4409eb); f_0043ba00(cpu);
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440a00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440a00); }
 let mut pc: u32 = 0x440a00;
 loop { match pc {
 0x440a00 => {
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50befcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x440a19); f_00478110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440a20); }
 let mut pc: u32 = 0x440a20;
 loop { match pc {
 0x440a20 => {
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50befcu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x440a39); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440a5b; continue; }
  pc = 0x440a40; continue;
 }
 0x440a40 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x1b3u32; cpu.push(v); }
  { let v = 0x4c0430u32; cpu.push(v); }
  cpu.push(0x440a54); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440a5b => {
  { let v: u16 = cpu.r16(0x7u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0xffffu16); }
  if cpu.zf { pc = 0x440b22; continue; }
  pc = 0x440a69; continue;
 }
 0x440a69 => {
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x440a74); f_00477ae0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440a96; continue; }
  pc = 0x440a7b; continue;
 }
 0x440a7b => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x1bdu32; cpu.push(v); }
  { let v = 0x4c0b74u32; cpu.push(v); }
  cpu.push(0x440a8f); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440a96 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x51c099u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x3u8); }
  if cpu.zf { pc = 0x440b22; continue; }
  pc = 0x440aae; continue;
 }
 0x440aae => {
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x440b22; continue; }
  pc = 0x440ab3; continue;
 }
 0x440ab3 => {
  { cpu.sub32(cpu.esi, 0xfeu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x440b0b; continue; }
  pc = 0x440abb; continue;
 }
 0x440abb => {
  if cpu.zf { pc = 0x440b04; continue; }
  pc = 0x440abd; continue;
 }
 0x440abd => {
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440b22; continue; }
  pc = 0x440ac2; continue;
 }
 0x440ac2 => {
  cpu.poll(); pc = cpu.r32(0x440b28u32.wrapping_add(cpu.esi.wrapping_mul(4))); continue;
 }
 0x440ac9 => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440ad7 => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x1u8); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440ae6 => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8((cpu.edx as u8), 0x2u8); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440af5 => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x3u8); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440b04 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440b0b => {
  { cpu.sub32(cpu.esi, 0xffu32); }
  if !cpu.zf { pc = 0x440b22; continue; }
  pc = 0x440b13; continue;
 }
 0x440b13 => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8((cpu.edx as u8), 0xffu8); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440b22 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440b40); }
 let mut pc: u32 = 0x440b40;
 loop { match pc {
 0x440b40 => {
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50befcu32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x440b5a); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440b7d; continue; }
  pc = 0x440b61; continue;
 }
 0x440b61 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x208u32; cpu.push(v); }
  { let v = 0x4c0430u32; cpu.push(v); }
  cpu.push(0x440b75); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440b7d => {
  { let v: u16 = cpu.r16(0x7u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0xffffu16); }
  if !cpu.zf { pc = 0x440b8c; continue; }
  pc = 0x440b87; continue;
 }
 0x440b87 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440b8c => {
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x440b97); f_00477ae0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440bba; continue; }
  pc = 0x440b9e; continue;
 }
 0x440b9e => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x212u32; cpu.push(v); }
  { let v = 0x4c0b74u32; cpu.push(v); }
  cpu.push(0x440bb2); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440bba => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x51c099u32.wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x440bd9; continue; }
  pc = 0x440bd4; continue;
 }
 0x440bd4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440bd9 => {
  { cpu.sub32(cpu.esi, 0xfeu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x440c34; continue; }
  pc = 0x440be1; continue;
 }
 0x440be1 => {
  if cpu.zf { pc = 0x440c2c; continue; }
  pc = 0x440be3; continue;
 }
 0x440be3 => {
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x440c3c; continue; }
  pc = 0x440be7; continue;
 }
 0x440be7 => {
  cpu.poll(); pc = cpu.r32(0x440c54u32.wrapping_add(cpu.esi.wrapping_mul(4))); continue;
 }
 0x440bee => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440bfd => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x1u8); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440c0d => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8((cpu.edx as u8), 0x2u8); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440c1d => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub8((cpu.ebx as u8), (cpu.ecx as u8)); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440c2c => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440c34 => {
  { cpu.sub32(cpu.esi, 0xffu32); }
  if cpu.zf { pc = 0x440c41; continue; }
  pc = 0x440c3c; continue;
 }
 0x440c3c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440c41 => {
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8((cpu.edx as u8), 0xffu8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440c70); }
 let mut pc: u32 = 0x440c70;
 loop { match pc {
 0x440c70 => {
  { let v: u32 = cpu.r32(0x50befcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x440c82); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440ca3; continue; }
  pc = 0x440c89; continue;
 }
 0x440c89 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x25bu32; cpu.push(v); }
  { let v = 0x4c0430u32; cpu.push(v); }
  cpu.push(0x440c9d); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440ca3 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x7u32.wrapping_add(cpu.eax)), 0xffffu16); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440cc0); }
 let mut pc: u32 = 0x440cc0;
 loop { match pc {
 0x440cc0 => {
  cpu.push(0x440cc5); f_00477ad0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440ce6; continue; }
  pc = 0x440cc9; continue;
 }
 0x440cc9 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x274u32; cpu.push(v); }
  { let v = 0x4c5064u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x440ce2); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440ce6 => {
  { let v: u8 = cpu.r8(0x50bef8u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(0x4eu32); cpu.eax = v; }
  { let v: u32 = 0xc8u32; cpu.ecx = v; }
  pc = 0x440cfb; continue;
 }
 0x440cfb => {
  { cpu.sub8(cpu.r8(0xffffffc8u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x440d08; continue; }
  pc = 0x440d01; continue;
 }
 0x440d01 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x440d08; continue; }
  pc = 0x440d05; continue;
 }
 0x440d05 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x7u32.wrapping_add(cpu.eax), v); }
  pc = 0x440d08; continue;
 }
 0x440d08 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x5bu32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x440cfb; continue; }
  pc = 0x440d0e; continue;
 }
 0x440d0e => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440d10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440d10); }
 let mut pc: u32 = 0x440d10;
 loop { match pc {
 0x440d10 => {
  { let v: u32 = cpu.r32(0x50befcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x440d22); f_00415c70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440d40; continue; }
  pc = 0x440d29; continue;
 }
 0x440d29 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x298u32; cpu.push(v); }
  { let v = 0x4c5078u32; cpu.push(v); }
  cpu.push(0x440d3d); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x440d40; continue;
 }
 0x440d40 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440d50); }
 let mut pc: u32 = 0x440d50;
 loop { match pc {
 0x440d50 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x440d5b); f_004604b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440d60); }
 let mut pc: u32 = 0x440d60;
 loop { match pc {
 0x440d60 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4))), cpu.ecx); cpu.w32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440d80); }
 let mut pc: u32 = 0x440d80;
 loop { match pc {
 0x440d80 => {
  { let v: u32 = cpu.r32(0x50bea4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440db0); }
 let mut pc: u32 = 0x440db0;
 loop { match pc {
 0x440db0 => {
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.r32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4))), cpu.ecx); cpu.w32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440dd0); }
 let mut pc: u32 = 0x440dd0;
 loop { match pc {
 0x440dd0 => {
  { let v: u32 = cpu.r32(0x50bea4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50b850u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440e00); }
 let mut pc: u32 = 0x440e00;
 loop { match pc {
 0x440e00 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x68u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x440e16; continue;
 }
 0x440e16 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x440e1d); f_00440200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x440eaf; continue; }
  pc = 0x440e28; continue;
 }
 0x440e28 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50de54u32.wrapping_add(cpu.edx.wrapping_mul(2))); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))), 0x3au8); }
  if !cpu.zf { pc = 0x440e9c; continue; }
  pc = 0x440e3e; continue;
 }
 0x440e3e => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x440e56); f_0043ff00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x440ec6; continue; }
  pc = 0x440e5d; continue;
 }
 0x440e5d => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = 0x50b8c0u32; cpu.eax = v; }
  pc = 0x440e66; continue;
 }
 0x440e66 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x440e8e; continue; }
  pc = 0x440e70; continue;
 }
 0x440e70 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x440e8a; continue; }
  pc = 0x440e74; continue;
 }
 0x440e74 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x440e8e; continue; }
  pc = 0x440e80; continue;
 }
 0x440e80 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x440e66; continue; }
  pc = 0x440e8a; continue;
 }
 0x440e8a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x440e93; continue;
 }
 0x440e8e => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x440e93; continue;
 }
 0x440e93 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x440edd; continue; }
  pc = 0x440e97; continue;
 }
 0x440e97 => {
  cpu.poll(); pc = 0x440e16; continue;
 }
 0x440e9c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x440ea3); f_00440130(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x440f0f; continue; }
  pc = 0x440eaa; continue;
 }
 0x440eaa => {
  cpu.poll(); pc = 0x440e16; continue;
 }
 0x440eaf => {
  { let v = 0x4c50fcu32; cpu.push(v); }
  cpu.push(0x440eb9); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x68u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440ec6 => {
  { let v = 0x4c50d4u32; cpu.push(v); }
  cpu.push(0x440ed0); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x68u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440edd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x440ee4); f_00440130(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440f02; continue; }
  pc = 0x440eeb; continue;
 }
 0x440eeb => {
  { let v = 0x4c50b0u32; cpu.push(v); }
  cpu.push(0x440ef5); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x68u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440f02 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x68u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440f0f => {
  { let v = 0x4c5090u32; cpu.push(v); }
  cpu.push(0x440f19); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x68u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440f30); }
 let mut pc: u32 = 0x440f30;
 loop { match pc {
 0x440f30 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x440f9c; continue; }
  pc = 0x440f40; continue;
 }
 0x440f40 => {
  { cpu.sub32(cpu.edx, 0xau32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x440f9c; continue; }
  pc = 0x440f45; continue;
 }
 0x440f45 => {
  { let v: u8 = cpu.r8(0x50befcu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf00u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x50bf04u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xdu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xeu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x50b8c0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfu32.wrapping_add(cpu.esp); cpu.ebx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x440f92); f_0042f6f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x440f9c => {
  { let v = 0x4c5124u32; cpu.push(v); }
  { let v = 0x4c5120u32; cpu.push(v); }
  cpu.push(0x440fab); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440fc0); }
 let mut pc: u32 = 0x440fc0;
 loop { match pc {
 0x440fc0 => {
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50befcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 5u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x440fdf); f_0040ff30(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440ff0); }
 let mut pc: u32 = 0x440ff0;
 loop { match pc {
 0x440ff0 => {
  { let v: u32 = cpu.r32(0x50bf08u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bf04u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50befcu32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x441016); f_00416ed0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441020); }
 let mut pc: u32 = 0x441020;
 loop { match pc {
 0x441020 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x441027); f_00419b10(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x50b8c0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441050); }
 let mut pc: u32 = 0x441050;
 loop { match pc {
 0x441050 => {
  { let v: u32 = cpu.r32(0x50befcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x441062); f_00437500(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441070); }
 let mut pc: u32 = 0x441070;
 loop { match pc {
 0x441070 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x50b988u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50b924u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf08u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf04u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50befcu32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x50b8c0u32; cpu.push(v); }
  cpu.push(0x4410bc); f_0043e740(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4410da; continue; }
  pc = 0x4410c3; continue;
 }
 0x4410c3 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x3bau32; cpu.push(v); }
  { let v = 0x4c5138u32; cpu.push(v); }
  cpu.push(0x4410d7); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4410da; continue;
 }
 0x4410da => {
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004410e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4410e0); }
 let mut pc: u32 = 0x4410e0;
 loop { match pc {
 0x4410e0 => {
  { let v: u8 = cpu.r8(0x50bf08u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf04u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf00u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50bef8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x441106); f_0047a850(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441110); }
 let mut pc: u32 = 0x441110;
 loop { match pc {
 0x441110 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x50b988u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50b924u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf0cu32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf08u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf04u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50befcu32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x50b8c0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x441162); f_0043ec20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441180; continue; }
  pc = 0x441169; continue;
 }
 0x441169 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x3f6u32; cpu.push(v); }
  { let v = 0x4c46b8u32; cpu.push(v); }
  cpu.push(0x44117d); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x441180; continue;
 }
 0x441180 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441190); }
 let mut pc: u32 = 0x441190;
 loop { match pc {
 0x441190 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x50bf04u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bf08u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50bf0cu32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50befcu32); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x50b924u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x50b988u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50bf10u32); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.edi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4411e8); f_00477ad0(cpu);
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x4411f1; continue;
 }
 0x4411f1 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x45u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edx, cpu.ebp); }
  if !cpu.zf { pc = 0x4411fb; continue; }
  pc = 0x4411fa; continue;
 }
 0x4411fa => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4411fb; continue;
 }
 0x4411fb => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x441211; continue; }
  pc = 0x4411ff; continue;
 }
 0x4411ff => {
  { let v: u32 = cpu.eax.wrapping_add(0x5bu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xc8u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4411f1; continue; }
  pc = 0x44120b; continue;
 }
 0x44120b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  pc = 0x441216; continue;
 }
 0x441211 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  pc = 0x441216; continue;
 }
 0x441216 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x441262; continue; }
  pc = 0x44121a; continue;
 }
 0x44121a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x50b8c0u32; cpu.push(v); }
  cpu.push(0x441244); f_0043e980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441262; continue; }
  pc = 0x44124b; continue;
 }
 0x44124b => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x449u32; cpu.push(v); }
  { let v = 0x4c5148u32; cpu.push(v); }
  cpu.push(0x44125f); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x441262; continue;
 }
 0x441262 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441270); }
 let mut pc: u32 = 0x441270;
 loop { match pc {
 0x441270 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x441277); f_00471e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x441283; continue; }
  pc = 0x44127e; continue;
 }
 0x44127e => {
  f_004533d0(cpu); return;
 }
 0x441283 => {
  f_00450f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441290); }
 let mut pc: u32 = 0x441290;
 loop { match pc {
 0x43f110 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x50b554u32, v); }
  cpu.push(0x43f11f); f_0043f130(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441290 => {
  cpu.poll(); pc = 0x43f110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004412a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4412a0); }
 let mut pc: u32 = 0x4412a0;
 loop { match pc {
 0x4412a0 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4413da; continue; }
  pc = 0x4412b0; continue;
 }
 0x4412b0 => {
  { cpu.sub32(cpu.eax, 0x32u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4413da; continue; }
  pc = 0x4412b9; continue;
 }
 0x4412b9 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x51b2c0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4412e3; continue; }
  pc = 0x4412cd; continue;
 }
 0x4412cd => {
  { let v = 0x4c5174u32; cpu.push(v); }
  { let v = 0x4c5120u32; cpu.push(v); }
  cpu.push(0x4412dc); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4412e3 => {
  { let v: u32 = 0x50b8c0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x51b2c1u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x50bf00u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.w8(0x51b2c0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2eeu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf04u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b2efu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf08u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2f0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf0cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b2f1u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf10u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2f2u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf14u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b2f3u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf18u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2f4u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf1cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b2f5u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf20u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2f6u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b2fcu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf28u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2f7u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf2cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b2f8u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf30u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2f9u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf34u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b2fau32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf38u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2feu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf3cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b2fbu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2ffu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4413da => {
  { let v = 0x4c515cu32; cpu.push(v); }
  { let v = 0x4c5120u32; cpu.push(v); }
  cpu.push(0x4413e9); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004413f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4413f0); }
 let mut pc: u32 = 0x4413f0;
 loop { match pc {
 0x4413f0 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x441465; continue; }
  pc = 0x4413fc; continue;
 }
 0x4413fc => {
  { cpu.sub32(cpu.eax, 0x32u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x441465; continue; }
  pc = 0x441401; continue;
 }
 0x441401 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x50b8c0u32; cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x51b2e5u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x50b924u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b2fdu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf00u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b300u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf04u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51b301u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51b302u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441465 => {
  { let v = 0x4c515cu32; cpu.push(v); }
  { let v = 0x4c5120u32; cpu.push(v); }
  cpu.push(0x441474); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441480); }
 let mut pc: u32 = 0x441480;
 loop { match pc {
 0x441480 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x44156c; continue; }
  pc = 0x441491; continue;
 }
 0x441491 => {
  { cpu.sub32(cpu.ecx, 0x15u32); }
  if (cpu.sf == cpu.of) { pc = 0x44156c; continue; }
  pc = 0x44149a; continue;
 }
 0x44149a => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x517bb0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4414c6; continue; }
  pc = 0x4414b0; continue;
 }
 0x4414b0 => {
  { let v = 0x4c51b0u32; cpu.push(v); }
  { let v = 0x4c5120u32; cpu.push(v); }
  cpu.push(0x4414bf); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4414c6 => {
  { let v: u32 = 0x50b8c0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x517bb2u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x50bf00u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.w8(0x517bb0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x517bd0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf04u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x517bd3u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf08u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x517bd4u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf0cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x517bd5u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf10u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x517bd6u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf14u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x517bd7u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf18u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x517bd8u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf1cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x517bd1u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50b924u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x517bd2u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x517bd9u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44156c => {
  { let v = 0x4c5198u32; cpu.push(v); }
  { let v = 0x4c5120u32; cpu.push(v); }
  cpu.push(0x44157b); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441590); }
 let mut pc: u32 = 0x441590;
 loop { match pc {
 0x441590 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x4416ed; continue; }
  pc = 0x4415a1; continue;
 }
 0x4415a1 => {
  { cpu.sub32(cpu.eax, 0x64u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4416ed; continue; }
  pc = 0x4415aa; continue;
 }
 0x4415aa => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x4fa524u32; cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = 0x51c08cu32.wrapping_add(cpu.edx); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  pc = 0x4415c0; continue;
 }
 0x4415c0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4415e8; continue; }
  pc = 0x4415ca; continue;
 }
 0x4415ca => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4415e4; continue; }
  pc = 0x4415ce; continue;
 }
 0x4415ce => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4415e8; continue; }
  pc = 0x4415da; continue;
 }
 0x4415da => {
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x4415c0; continue; }
  pc = 0x4415e4; continue;
 }
 0x4415e4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4415ed; continue;
 }
 0x4415e8 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4415ed; continue;
 }
 0x4415ed => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x441608; continue; }
  pc = 0x4415f1; continue;
 }
 0x4415f1 => {
  { let v = 0x4c51e8u32; cpu.push(v); }
  { let v = 0x4c5120u32; cpu.push(v); }
  cpu.push(0x441600); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441608 => {
  { let v: u32 = 0x50b8c0u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x51c028u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x50b924u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u8 = cpu.r8(0x50b988u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51c09du32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf00u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51c020u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf04u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51c021u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf08u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51c022u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf0cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51c023u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf10u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51c024u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf14u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51c025u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf18u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51c026u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf1cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51c027u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf20u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51c099u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf24u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51c09au32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x50bf28u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x51c09bu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x51c09cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4416ed => {
  { let v = 0x4c51d0u32; cpu.push(v); }
  { let v = 0x4c5120u32; cpu.push(v); }
  cpu.push(0x4416fc); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441710); }
 let mut pc: u32 = 0x441710;
 loop { match pc {
 0x441710 => {
  { let v: u32 = cpu.r32(0x50befcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x441722); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441741; continue; }
  pc = 0x441729; continue;
 }
 0x441729 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x550u32; cpu.push(v); }
  { let v = 0x4c0430u32; cpu.push(v); }
  cpu.push(0x44173d); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441741 => {
  { let v: u16 = cpu.r16(0x7u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0xffffu16); }
  if cpu.zf { pc = 0x441779; continue; }
  pc = 0x44174b; continue;
 }
 0x44174b => {
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x441756); f_00477ae0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441775; continue; }
  pc = 0x44175d; continue;
 }
 0x44175d => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x55au32; cpu.push(v); }
  { let v = 0x4c0b74u32; cpu.push(v); }
  cpu.push(0x441771); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441775 => {
  { let v: u8 = 0x0u8; cpu.w8(0x3du32.wrapping_add(cpu.eax), v); }
  pc = 0x441779; continue;
 }
 0x441779 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441780); }
 let mut pc: u32 = 0x441780;
 loop { match pc {
 0x441780 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x441896; continue; }
  pc = 0x441790; continue;
 }
 0x441790 => {
  { cpu.sub32(cpu.eax, 0x64u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x441896; continue; }
  pc = 0x441799; continue;
 }
 0x441799 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = 0x50b8c0u32; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x518368u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = 0x51837cu32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = 0x50b924u32; cpu.edi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = 0x518390u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x50b988u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = 0x5183a4u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x50b9ecu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = 0x5183b8u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = 0x5183ccu32.wrapping_add(cpu.edx); cpu.edx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x50ba50u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x50bab4u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441896 => {
  { let v = 0x4c51d0u32; cpu.push(v); }
  { let v = 0x4c5120u32; cpu.push(v); }
  cpu.push(0x4418a5); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004418b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4418b0); }
 let mut pc: u32 = 0x4418b0;
 loop { match pc {
 0x4418b0 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4418bb); f_0043be00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004418c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4418c0); }
 let mut pc: u32 = 0x4418c0;
 loop { match pc {
 0x4418c0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50bf0cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf08u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4418d4); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4418f5; continue; }
  pc = 0x4418db; continue;
 }
 0x4418db => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x5a6u32; cpu.push(v); }
  { let v = 0x4c521cu32; cpu.push(v); }
  cpu.push(0x4418ef); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4418f5 => {
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.eax)), 0x47u8); }
  if cpu.zf { pc = 0x4419be; continue; }
  pc = 0x4418ff; continue;
 }
 0x4418ff => {
  { let v: u32 = cpu.r32(0x50bf10u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x441910; continue; }
  pc = 0x441909; continue;
 }
 0x441909 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x441965; continue;
 }
 0x441910 => {
  cpu.push(0x441915); f_00460450(cpu);
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  if cpu.zf { pc = 0x44194e; continue; }
  pc = 0x44191a; continue;
 }
 0x44191a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x44195c; continue; }
  pc = 0x44191d; continue;
 }
 0x44191d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x441942; continue; }
  pc = 0x441920; continue;
 }
 0x441920 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x5dfu32; cpu.push(v); }
  { let v = 0x4c5208u32; cpu.push(v); }
  { let v = 0x4bfb5cu32; cpu.push(v); }
  cpu.push(0x441939); f_00453e00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x441965; continue;
 }
 0x441942 => {
  let t = cpu.r32(0x5255fcu32); cpu.push(0x441948); cpu.call(t);
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x441965; continue;
 }
 0x44194e => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44195c; continue; }
  pc = 0x441953; continue;
 }
 0x441953 => {
  let t = cpu.r32(0x5255fcu32); cpu.push(0x441959); cpu.call(t);
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x441962; continue;
 }
 0x44195c => {
  let t = cpu.r32(0x5255fcu32); cpu.push(0x441962); cpu.call(t);
  pc = 0x441962; continue;
 }
 0x441962 => {
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  pc = 0x441965; continue;
 }
 0x441965 => {
  { cpu.sub32(cpu.edx, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x4419ab; continue; }
  pc = 0x44196a; continue;
 }
 0x44196a => {
  { let v: u32 = cpu.edx; cpu.esi = v; }
  pc = 0x44196c; continue;
 }
 0x44196c => {
  { let v: u8 = cpu.r8(0x50bf0cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf08u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50bf04u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50bf00u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b8c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4419a5); f_00479cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { cpu.poll(); pc = 0x44196c; continue; }
  pc = 0x4419ab; continue;
 }
 0x4419ab => {
  cpu.push(0x4419b0); f_0043b2c0(cpu);
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4419bb); f_004798c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x4419be; continue;
 }
 0x4419be => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004419d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4419d0); }
 let mut pc: u32 = 0x4419d0;
 loop { match pc {
 0x4419d0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50bf0cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf08u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4419e3); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441a03; continue; }
  pc = 0x4419ea; continue;
 }
 0x4419ea => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x611u32; cpu.push(v); }
  { let v = 0x4c521cu32; cpu.push(v); }
  cpu.push(0x4419fe); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441a03 => {
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.eax)), 0x47u8); }
  if cpu.zf { pc = 0x441a78; continue; }
  pc = 0x441a09; continue;
 }
 0x441a09 => {
  { let v: u8 = cpu.r8(0x50bf0cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf08u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50bf04u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50bf00u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x50b8c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441a42); f_00479cf0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x441a4f); f_00477ae0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441a6f; continue; }
  pc = 0x441a56; continue;
 }
 0x441a56 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x63cu32; cpu.push(v); }
  { let v = 0x4c0b74u32; cpu.push(v); }
  cpu.push(0x441a6a); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441a6f => {
  { let v: u8 = cpu.r8(0x50bf10u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4eu32.wrapping_add(cpu.eax), v); }
  pc = 0x441a78; continue;
 }
 0x441a78 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441a80); }
 let mut pc: u32 = 0x441a80;
 loop { match pc {
 0x441a80 => {
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x441a8b); f_00477bf0(cpu);
  { let v: u32 = cpu.r32(0x50bea0u32); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50b850u32.wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441aa0); }
 let mut pc: u32 = 0x441aa0;
 loop { match pc {
 0x441aa0 => {
  { let v: u8 = cpu.r8(0x50befcu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bef8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x441ab3); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441ad3; continue; }
  pc = 0x441aba; continue;
 }
 0x441aba => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x66bu32; cpu.push(v); }
  { let v = 0x4c0430u32; cpu.push(v); }
  cpu.push(0x441ace); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441ad3 => {
  { let v: u16 = cpu.r16(0x5u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441add); f_00404c40(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x441aff; continue; }
  pc = 0x441ae6; continue;
 }
 0x441ae6 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x677u32; cpu.push(v); }
  { let v = 0x4c0dd0u32; cpu.push(v); }
  cpu.push(0x441afa); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441aff => {
  { let v: u8 = cpu.r8(0x50bf04u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bf00u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x441b11); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441b31; continue; }
  pc = 0x441b18; continue;
 }
 0x441b18 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x683u32; cpu.push(v); }
  { let v = 0x4c0430u32; cpu.push(v); }
  cpu.push(0x441b2c); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441b31 => {
  { let v: u16 = cpu.r16(0x5u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441b3b); f_00404c40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441b5b; continue; }
  pc = 0x441b42; continue;
 }
 0x441b42 => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x68fu32; cpu.push(v); }
  { let v = 0x4c0dd0u32; cpu.push(v); }
  cpu.push(0x441b56); f_00453e00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441b5b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50bf08u32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 6u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441b81); f_0040eee0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441b90); }
 let mut pc: u32 = 0x441b90;
 loop { match pc {
 0x441b90 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441bb6); f_00403780(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50c088u32, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50c08cu32, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50c090u32, v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50c094u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50c098u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50c09cu32, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441c00); }
 let mut pc: u32 = 0x441c00;
 loop { match pc {
 0x441c00 => {
  { let v: u32 = cpu.r32(0x50c09cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50c098u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50c094u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50c090u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50c08cu32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50c088u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441c2d); f_0040eee0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x441c37); f_0041d6a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441c40); }
 let mut pc: u32 = 0x441c40;
 loop { match pc {
 0x441c40 => {
  { let v: u8 = cpu.r8(0x50befcu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bef8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x441c56); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441c79; continue; }
  pc = 0x441c5d; continue;
 }
 0x441c5d => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x6f9u32; cpu.push(v); }
  { let v = 0x4c0430u32; cpu.push(v); }
  cpu.push(0x441c71); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441c79 => {
  { let v: u16 = cpu.r16(0x5u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441c83); f_00404c40(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x441ca8; continue; }
  pc = 0x441c8c; continue;
 }
 0x441c8c => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x705u32; cpu.push(v); }
  { let v = 0x4c0dd0u32; cpu.push(v); }
  cpu.push(0x441ca0); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441ca8 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441ccb); f_00403780(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x441cec); f_0040eee0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441d00); }
 let mut pc: u32 = 0x441d00;
 loop { match pc {
 0x441d00 => {
  { let v: u8 = cpu.r8(0x50befcu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bef8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x441d16); f_0042f730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x441d39; continue; }
  pc = 0x441d1d; continue;
 }
 0x441d1d => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x738u32; cpu.push(v); }
  { let v = 0x4c0430u32; cpu.push(v); }
  cpu.push(0x441d31); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441d39 => {
  { let v: u16 = cpu.r16(0x5u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441d43); f_00404c40(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x441d68; continue; }
  pc = 0x441d4c; continue;
 }
 0x441d4c => {
  { let v = 0x4c4fecu32; cpu.push(v); }
  { let v = 0x744u32; cpu.push(v); }
  { let v = 0x4c0dd0u32; cpu.push(v); }
  cpu.push(0x441d60); f_00453e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x441d68 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441d8b); f_00403780(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 7u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x441db9); f_0040eee0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441dd0); }
 let mut pc: u32 = 0x441dd0;
 loop { match pc {
 0x441dd0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bef8u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x441e00); f_00410f10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441e10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441e10); }
 let mut pc: u32 = 0x441e10;
 loop { match pc {
 0x441e10 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x50befcu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x50bef8u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x441e40); f_00411150(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00441e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x441e50); }
 let mut pc: u32 = 0x441e50;
 loop { match pc {
 0x441e50 => {
  { let v: u32 = cpu.r32(0x50bf1cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50bf18u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50bf14u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf10u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf0cu32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf08u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf04u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bf00u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50befcu32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50bef8u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x441eb2); f_0040f230(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
