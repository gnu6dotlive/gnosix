// Exponential approach towards a target, frame-rate independent; reduced
// motion lands at once (the contracts of v2: "snap").
export function approach(cur, target, dt, tau, reduced = false) {
  if (reduced || !(tau > 0)) return target;
  return target + (cur - target) * Math.exp(-dt / tau);
}
