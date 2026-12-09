/* ---------- Hyprland's options: one table ----------
   Each row drives the default, the inspector, Settings › Fenêtres, the engine
   (S.wm.cfg) and the line written into the signed block. Nothing is listed twice.
   [key, default, control, engine key or null, hyprland.conf path or null, Settings group] */

const WM_OPTS = [
  ['layout', 'dwindle', ['select', ['dwindle', 'master']], 'layout', 'general:layout', 'general'],
  ['gapsIn', 5, ['range', 0, 20, 1], 'gapsIn', 'general:gaps_in', 'general'],
  ['gapsOut', 10, ['range', 0, 40, 1], 'gapsOut', 'general:gaps_out', 'general'],
  ['borderSize', 2, ['range', 0, 6, 1], null, 'general:border_size', 'general'],
  ['resizeOnBorder', true, ['toggle'], null, 'general:resize_on_border', 'general'],
  ['extendBorderGrab', 12, ['range', 0, 40, 1], null, 'general:extend_border_grab_area', 'general'],

  ['followMouse', 1, ['select', [0, 1, 2, 3]], null, 'input:follow_mouse', 'focus'],
  ['mouseRefocus', true, ['toggle'], null, 'input:mouse_refocus', 'focus'],
  ['focusOnClose', 0, ['select', [0, 1]], 'focusOnClose', 'input:focus_on_close', 'focus'],

  ['forceSplit', 0, ['select', [0, 1, 2]], 'forceSplit', 'dwindle:force_split', 'dwindle'],
  ['preserveSplit', true, ['toggle'], 'preserveSplit', 'dwindle:preserve_split', 'dwindle'],
  ['smartSplit', false, ['toggle'], 'smartSplit', 'dwindle:smart_split', 'dwindle'],
  ['splitWidthMultiplier', 1, ['range', .3, 2, .05], 'splitWidthMultiplier', 'dwindle:split_width_multiplier', 'dwindle'],
  ['defaultSplitRatio', 1, ['range', .2, 1.8, .05], 'defaultSplitRatio', 'dwindle:default_split_ratio', 'dwindle'],
  ['useActiveForSplits', true, ['toggle'], 'useActiveForSplits', 'dwindle:use_active_for_splits', 'dwindle'],
  ['specialScale', .92, ['range', .6, 1, .01], 'specialScale', 'dwindle:special_scale_factor', 'dwindle'],

  ['mfact', .55, ['range', .2, .8, .01], 'mfact', 'master:mfact', 'master'],
  ['orientation', 'left', ['select', ORIENTATIONS], 'orientation', 'master:orientation', 'master'],
  ['newStatus', 'slave', ['select', ['master', 'slave', 'inherit']], 'newStatus', 'master:new_status', 'master'],
  ['newOnTop', false, ['toggle'], 'newOnTop', 'master:new_on_top', 'master'],
  ['dropAtCursor', true, ['toggle'], 'dropAtCursor', 'master:drop_at_cursor', 'master'],

  ['groupBar', 22, ['range', 16, 32, 1], null, 'group:groupbar:height', 'groups'],

  ['workspaceBackAndForth', false, ['toggle'], 'workspaceBackAndForth', 'binds:workspace_back_and_forth', 'workspaces'],
  ['closeSpecialOnEmpty', true, ['toggle'], 'closeSpecialOnEmpty', 'misc:close_special_on_empty', 'workspaces'],
  ['newTakesOverFullscreen', 0, ['select', [0, 1, 2]], 'newTakesOverFullscreen', 'misc:new_window_takes_over_fullscreen', 'workspaces'],

  ['winRounding', 10, ['range', 0, 24, 1], null, 'decoration:rounding', 'decoration'],
  ['activeOpacity', 1, ['range', .5, 1, .02], null, 'decoration:active_opacity', 'decoration'],
  ['inactiveOpacity', 1, ['range', .5, 1, .02], null, 'decoration:inactive_opacity', 'decoration'],
  ['dimInactive', false, ['toggle'], null, 'decoration:dim_inactive', 'decoration'],
  ['dimStrength', .2, ['range', 0, .8, .02], null, 'decoration:dim_strength', 'decoration'],
  ['dimSpecial', .45, ['range', 0, .9, .05], null, 'decoration:dim_special', 'decoration'],
  ['shadow', true, ['toggle'], null, 'decoration:shadow:enabled', 'decoration'],
  ['shadowRange', 18, ['range', 0, 40, 1], null, 'decoration:shadow:range', 'decoration'],

  ['wsAnim', 'slide', ['select', ['slide', 'slidevert', 'fade', 'slidefade', 'none']], null, null, 'animations'],
  ['popin', 86, ['range', 50, 100, 1], null, null, 'animations'],
  ['winAnimMs', 1, ['range', .4, 2, .05], null, null, 'animations'],
];
const WM_GROUPS = ['general', 'focus', 'dwindle', 'master', 'groups', 'workspaces', 'decoration', 'animations', 'rules'];
const WM_OPT = Object.fromEntries(WM_OPTS.map(o => [o[0], o]));
for (const [k, d] of WM_OPTS) { DEFAULTS[k] = d; if (P[k] === undefined) P[k] = d; }
// Window rules (Settings › Fenêtres › Règles): data, not parameters.
DEFAULTS.rules = [{ app: 'calc', float: true, w: 360, h: 520 }, { app: 'spotify', ws: 2, silent: true }];
if (!Array.isArray(P.rules)) P.rules = JSON.parse(JSON.stringify(DEFAULTS.rules));

function syncWmCfg() {
  for (const [k, , , ek] of WM_OPTS) if (ek) S.wm.cfg[ek] = P[k];
  S.wm.rules = P.rules;
}

// What the signed block says about windows: options, colours, animations, rules.
const hex8 = c => 'rgba(' + c.replace('#', '') + 'ff)';
function wmConfigLines() {
  const opts = {};
  for (const [k, , , , path] of WM_OPTS) if (path) opts[path] = P[k];
  opts['general:col.active_border'] = `${hex8(P.activeA)} ${hex8(P.activeB)} ${P.gradAngle}deg`;
  opts['general:col.inactive_border'] = hex8(P.inactiveBorder);
  // the click/drag split of Super+right (J9): under the threshold it is a click
  opts['binds:drag_threshold'] = P.slop;
  const speed = (5 / P.winAnimMs).toFixed(1);
  const style = { slide: 'slide', slidevert: 'slidevert', fade: 'fade', slidefade: 'slidefade 20%' }[P.wsAnim];
  return [
    ...optionLines(opts),
    `animation = windows, 1, ${speed}, default, popin ${P.popin}%`,
    style ? `animation = workspaces, 1, ${speed}, default, ${style}` : 'animation = workspaces, 0',
    ...ruleLines(P.rules.filter(r => r.app)),
    'bindm = SUPER, mouse:272, movewindow',
    'bindm = SUPER, mouse:273, resizewindow',
    'bindc = SUPER, mouse:273, movetoworkspacesilent, special:stash',
  ];
}
// Options change often (a slider): write the block once they rest.
let cfgTimer = 0;
function syncConfigSoon() {
  const lines = wmConfigLines();
  if (JSON.stringify(lines) === JSON.stringify(S.reg.config || [])) return;
  clearTimeout(cfgTimer);
  cfgTimer = setTimeout(() => {
    const now2 = wmConfigLines();
    if (JSON.stringify(now2) === JSON.stringify(S.reg.config || [])) return;
    S.reg.config = now2;
    applyControls(t('why.options'));
  }, 450);
}
