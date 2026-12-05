#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_1500feee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500feee); }
 let mut pc: u32 = 0x1500feee;
 loop { match pc {
 0x1500feee => {
  cpu.poll(); pc = cpu.r32(0x150965e0u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500fef4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500fef4); }
 let mut pc: u32 = 0x1500fef4;
 loop { match pc {
 0x1500fef4 => {
  cpu.poll(); pc = cpu.r32(0x150965bcu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500fefa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500fefa); }
 let mut pc: u32 = 0x1500fefa;
 loop { match pc {
 0x1500fefa => {
  cpu.poll(); pc = cpu.r32(0x15096560u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff00); }
 let mut pc: u32 = 0x1500ff00;
 loop { match pc {
 0x1500ff00 => {
  cpu.poll(); pc = cpu.r32(0x15096544u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff06(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff06); }
 let mut pc: u32 = 0x1500ff06;
 loop { match pc {
 0x1500ff06 => {
  cpu.poll(); pc = cpu.r32(0x15096548u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff0c); }
 let mut pc: u32 = 0x1500ff0c;
 loop { match pc {
 0x1500ff0c => {
  cpu.poll(); pc = cpu.r32(0x150964d0u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff12(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff12); }
 let mut pc: u32 = 0x1500ff12;
 loop { match pc {
 0x1500ff12 => {
  cpu.poll(); pc = cpu.r32(0x150964b0u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff18); }
 let mut pc: u32 = 0x1500ff18;
 loop { match pc {
 0x1500ff18 => {
  cpu.poll(); pc = cpu.r32(0x150964a8u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff1e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff1e); }
 let mut pc: u32 = 0x1500ff1e;
 loop { match pc {
 0x1500ff1e => {
  cpu.poll(); pc = cpu.r32(0x15096498u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff24); }
 let mut pc: u32 = 0x1500ff24;
 loop { match pc {
 0x1500ff24 => {
  cpu.poll(); pc = cpu.r32(0x15096510u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff2a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff2a); }
 let mut pc: u32 = 0x1500ff2a;
 loop { match pc {
 0x1500ff2a => {
  cpu.poll(); pc = cpu.r32(0x150964f8u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff30); }
 let mut pc: u32 = 0x1500ff30;
 loop { match pc {
 0x1500ff30 => {
  cpu.poll(); pc = cpu.r32(0x150964e8u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff36(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff36); }
 let mut pc: u32 = 0x1500ff36;
 loop { match pc {
 0x1500ff36 => {
  cpu.poll(); pc = cpu.r32(0x1509648cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff3c); }
 let mut pc: u32 = 0x1500ff3c;
 loop { match pc {
 0x1500ff3c => {
  cpu.poll(); pc = cpu.r32(0x150964e4u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff42(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff42); }
 let mut pc: u32 = 0x1500ff42;
 loop { match pc {
 0x1500ff42 => {
  cpu.poll(); pc = cpu.r32(0x15096468u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff48); }
 let mut pc: u32 = 0x1500ff48;
 loop { match pc {
 0x1500ff48 => {
  cpu.poll(); pc = cpu.r32(0x1509646cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff4e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff4e); }
 let mut pc: u32 = 0x1500ff4e;
 loop { match pc {
 0x1500ff4e => {
  cpu.poll(); pc = cpu.r32(0x15096520u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff54(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff54); }
 let mut pc: u32 = 0x1500ff54;
 loop { match pc {
 0x1500ff54 => {
  cpu.poll(); pc = cpu.r32(0x15096578u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff5a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff5a); }
 let mut pc: u32 = 0x1500ff5a;
 loop { match pc {
 0x1500ff5a => {
  cpu.poll(); pc = cpu.r32(0x150965e4u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff60); }
 let mut pc: u32 = 0x1500ff60;
 loop { match pc {
 0x1500ff60 => {
  cpu.poll(); pc = cpu.r32(0x15096478u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff66); }
 let mut pc: u32 = 0x1500ff66;
 loop { match pc {
 0x1500ff66 => {
  cpu.poll(); pc = cpu.r32(0x15096448u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff6c); }
 let mut pc: u32 = 0x1500ff6c;
 loop { match pc {
 0x1500ff6c => {
  cpu.poll(); pc = cpu.r32(0x15096440u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff72(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff72); }
 let mut pc: u32 = 0x1500ff72;
 loop { match pc {
 0x1500ff72 => {
  cpu.poll(); pc = cpu.r32(0x15096444u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff78); }
 let mut pc: u32 = 0x1500ff78;
 loop { match pc {
 0x1500ff78 => {
  cpu.poll(); pc = cpu.r32(0x150964c0u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff7e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff7e); }
 let mut pc: u32 = 0x1500ff7e;
 loop { match pc {
 0x1500ff7e => {
  cpu.poll(); pc = cpu.r32(0x1509644cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff84); }
 let mut pc: u32 = 0x1500ff84;
 loop { match pc {
 0x1500ff84 => {
  cpu.poll(); pc = cpu.r32(0x1509640cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff8a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff8a); }
 let mut pc: u32 = 0x1500ff8a;
 loop { match pc {
 0x1500ff8a => {
  cpu.poll(); pc = cpu.r32(0x1509642cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff90); }
 let mut pc: u32 = 0x1500ff90;
 loop { match pc {
 0x1500ff90 => {
  cpu.poll(); pc = cpu.r32(0x15096414u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff96(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff96); }
 let mut pc: u32 = 0x1500ff96;
 loop { match pc {
 0x1500ff96 => {
  cpu.poll(); pc = cpu.r32(0x15096690u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ff9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ff9c); }
 let mut pc: u32 = 0x1500ff9c;
 loop { match pc {
 0x1500ff9c => {
  cpu.poll(); pc = cpu.r32(0x15096664u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffa2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffa2); }
 let mut pc: u32 = 0x1500ffa2;
 loop { match pc {
 0x1500ffa2 => {
  cpu.poll(); pc = cpu.r32(0x15096668u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffa8); }
 let mut pc: u32 = 0x1500ffa8;
 loop { match pc {
 0x1500ffa8 => {
  cpu.poll(); pc = cpu.r32(0x15096680u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffae); }
 let mut pc: u32 = 0x1500ffae;
 loop { match pc {
 0x1500ffae => {
  cpu.poll(); pc = cpu.r32(0x15096678u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffb4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffb4); }
 let mut pc: u32 = 0x1500ffb4;
 loop { match pc {
 0x1500ffb4 => {
  cpu.poll(); pc = cpu.r32(0x1509666cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffba); }
 let mut pc: u32 = 0x1500ffba;
 loop { match pc {
 0x1500ffba => {
  cpu.poll(); pc = cpu.r32(0x15096674u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffc0); }
 let mut pc: u32 = 0x1500ffc0;
 loop { match pc {
 0x1500ffc0 => {
  cpu.poll(); pc = cpu.r32(0x1509668cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffc6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffc6); }
 let mut pc: u32 = 0x1500ffc6;
 loop { match pc {
 0x1500ffc6 => {
  cpu.poll(); pc = cpu.r32(0x1509667cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffcc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffcc); }
 let mut pc: u32 = 0x1500ffcc;
 loop { match pc {
 0x1500ffcc => {
  cpu.poll(); pc = cpu.r32(0x15096684u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffd2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffd2); }
 let mut pc: u32 = 0x1500ffd2;
 loop { match pc {
 0x1500ffd2 => {
  cpu.poll(); pc = cpu.r32(0x15096688u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffd8); }
 let mut pc: u32 = 0x1500ffd8;
 loop { match pc {
 0x1500ffd8 => {
  cpu.poll(); pc = cpu.r32(0x15096660u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffde(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffde); }
 let mut pc: u32 = 0x1500ffde;
 loop { match pc {
 0x1500ffde => {
  cpu.poll(); pc = cpu.r32(0x15096670u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500ffe4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500ffe4); }
 let mut pc: u32 = 0x1500ffe4;
 loop { match pc {
 0x1500ffe4 => {
  cpu.poll(); pc = cpu.r32(0x15096694u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_150026e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x150026e0); }
 let mut pc: u32 = 0x150026e0;
 loop { match pc {
 0x150026e0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x150026e8); f_1500ff90(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15002718(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15002718); }
 let mut pc: u32 = 0x15002718;
 loop { match pc {
 0x15002718 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.sub16(cpu.r16(0x1501194eu32), 0x1u16); }
  if !cpu.zf { pc = 0x1500272b; continue; }
  pc = 0x15002724; continue;
 }
 0x15002724 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1500272b); f_1500ff60(cpu);
  pc = 0x1500272b; continue;
 }
 0x1500272b => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15002730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15002730); }
 let mut pc: u32 = 0x15002730;
 loop { match pc {
 0x15002730 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.sub16(cpu.r16(0x1501194eu32), 0x1u16); }
  if !cpu.zf { pc = 0x15002743; continue; }
  pc = 0x1500273c; continue;
 }
 0x1500273c => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x15002743); f_1500ff60(cpu);
  pc = 0x15002743; continue;
 }
 0x15002743 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15002748(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15002748); }
 let mut pc: u32 = 0x15002748;
 loop { match pc {
 0x15002748 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x15002751); f_1500ff72(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15002754(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15002754); }
 let mut pc: u32 = 0x15002754;
 loop { match pc {
 0x15002754 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1500275d); f_1500ff72(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15003891(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15003891); }
 let mut pc: u32 = 0x15003891;
 loop { match pc {
 0x15003891 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500420a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500420a); }
 let mut pc: u32 = 0x1500420a;
 loop { match pc {
 0x1500420a => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15006104(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15006104); }
 let mut pc: u32 = 0x15006104;
 loop { match pc {
 0x15006104 => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500610f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500610f); }
 let mut pc: u32 = 0x1500610f;
 loop { match pc {
 0x1500610f => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15006148(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15006148); }
 let mut pc: u32 = 0x15006148;
 loop { match pc {
 0x15006148 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x15006154); f_15005fd8(cpu);
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15006163(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15006163); }
 let mut pc: u32 = 0x15006163;
 loop { match pc {
 0x15006163 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x15006177); f_15005fd8(cpu);
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_150061d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x150061d8); }
 let mut pc: u32 = 0x150061d8;
 loop { match pc {
 0x150061d8 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x150061e6); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_150061f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x150061f7); }
 let mut pc: u32 = 0x150061f7;
 loop { match pc {
 0x150061f7 => {
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1500620d); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500627c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500627c); }
 let mut pc: u32 = 0x1500627c;
 loop { match pc {
 0x1500627c => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1500628a); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500629b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500629b); }
 let mut pc: u32 = 0x1500629b;
 loop { match pc {
 0x1500629b => {
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x150062b1); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15006320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15006320); }
 let mut pc: u32 = 0x15006320;
 loop { match pc {
 0x15006320 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1500632e); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500633f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500633f); }
 let mut pc: u32 = 0x1500633f;
 loop { match pc {
 0x1500633f => {
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x15006355); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_150063c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x150063c4); }
 let mut pc: u32 = 0x150063c4;
 loop { match pc {
 0x150063c4 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x150063d2); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_150063e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x150063e3); }
 let mut pc: u32 = 0x150063e3;
 loop { match pc {
 0x150063e3 => {
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x150063f9); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15006468(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15006468); }
 let mut pc: u32 = 0x15006468;
 loop { match pc {
 0x15006468 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x15006476); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_15006487(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x15006487); }
 let mut pc: u32 = 0x15006487;
 loop { match pc {
 0x15006487 => {
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1500649d); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500650c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500650c); }
 let mut pc: u32 = 0x1500650c;
 loop { match pc {
 0x1500650c => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1500651a); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500652b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500652b); }
 let mut pc: u32 = 0x1500652b;
 loop { match pc {
 0x1500652b => {
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x15006541); f_15005fd8(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1500c7ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1500c7ab); }
 let mut pc: u32 = 0x1500c7ab;
 loop { match pc {
 0x1500c7ab => {
  { let v: u32 = 0x15041c70u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x1500c7b2; continue;
 }
 0x1500c7b2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1501103cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x15011040u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x15011004u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.st(0) * cpu.rf32(0x15010f2cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.edi.wrapping_add(0x3cu32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1500c7b2; continue; }
  pc = 0x1500c7f6; continue;
 }
 0x1500c7f6 => {
  { let v: u32 = cpu.r32(0x15080d9cu32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x15011068u32), cpu.ebx); }
  if cpu.zf { pc = 0x1500c821; continue; }
  pc = 0x1500c804; continue;
 }
 0x1500c804 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x15011068u32, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x15080d9cu32); cpu.eax = v; }
  cpu.push(0x1500c815); f_1500cb4e(cpu);
  { let v: u32 = cpu.r32(0x1501106cu32); cpu.eax = v; }
  let t = cpu.r32(0x15010f98u32); cpu.push(0x1500c820); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1500c821; continue;
 }
 0x1500c821 => {
  { let v = 0x15041c70u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x15010f90u32); cpu.push(0x1500c82d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
