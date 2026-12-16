# Live run — AppStack live catalog refresh (gnosix #1, tranche 3)

Date: 2026-12-16. Scope: observe the XDG application catalog refresh in the
running product scene without restarting it, then restore the deployed binary.

## Provenance

- Source tree: branch `feat/appstack-catalog-qualification` (rebased on `origin/main`
  `3b49b625`, which carries tranche 1 and tranche 2).
- Lent binary (`gnos-ux-scene` release, features
  `component-lab,r12-production-client,r13-production-client,indicator-production-client`):
  `3548c5d9dcc8ee56161484f2f0e9740a0741075eaaa6043934dc803cbc06488d`
  (`bin.lent.sha256`, `bin.deployed.sha256`).
- Deployed binary before the run and after restoration:
  `d86e3a6d1791b8239e45fc9b3f6a9aa02c16837812df772022aa62e144d00a7c`
  (`bin.before.sha256` in the operator log, `bin.restored.sha256`).
- Scene process during the observations: **PID `1143470`** (`scene.pid`).
  Restored scene after putting the original binary back: PID `1144006`
  (`scene.restored.pid`), service `active`.

## Observations (OBSERVED)

Journal filtered on `_PID=1143470` and the restart timestamp; all four catalog
lines come from that same process.

1. Startup (`01-startup.log`, 16:34:44.053):
   `status=ready entries=183 visible=144 issues=1 issue_counts={MissingExec: 1} generation=f948cd6a102e20372aed4df3bd3d9088019400e0c1fded112ad36af271721b52`.
2. Install of `~/.local/share/applications/zz-gnosix-appstack-live-proof.desktop`
   (`02-install.log`, 16:34:47.581):
   `status=refreshed reason=event entries=184 visible=145 issues=1 ... scan_errors=1 scan_errors_total=1 watch_errors=0 generation=c0b28249b79b2c78497c6d5eb0dd076444c93391ee652b47c8860854daad0649 previous_generation=f948cd6a102e20372aed4df3bd3d9088019400e0c1fded112ad36af271721b52`.
3. Update of that file (`Name=Gnosix AppStack Live Proof Updated`)
   (`03-update.log`, 16:34:49.095):
   `status=refreshed reason=event entries=184 visible=145 ... scan_errors_total=2 watch_errors=0 generation=884d949d269d1822dde8a1526329df2180232843717ae69dba22c4c65ae1b6f1 previous_generation=c0b28249b79b2c78497c6d5eb0dd076444c93391ee652b47c8860854daad0649`.
4. Removal of the test file (`04-remove.log`, 16:34:50.607):
   `status=refreshed reason=event entries=183 visible=144 issues=1 ... scan_errors_total=3 watch_errors=0 generation=f948cd6a102e20372aed4df3bd3d9088019400e0c1fded112ad36af271721b52 previous_generation=884d949d269d1822dde8a1526329df2180232843717ae69dba22c4c65ae1b6f1`.

The removal generation returns exactly to the startup generation; entries and
visible counts return to 183 / 144. No scene restart occurred between the four
lines: the PID is unchanged.

## Restoration

The deployed binary was restored to the exact pre-run SHA-256
(`d86e3a6d…`), the scene restarted (`05-restored.log`, PID `1144006`), the
temporary `.desktop` file was removed, and the service is `active`. The temporary
backup copy was removed. The restored scene logs its normal startup line
(`status=ready entries=183 ... generation=f948cd6a…`).

The `GNOS_UX_DSC01_CONSUMER_INVALIDATE reason=TOPOLOGY_RECONCILE_FAILED routes=0`
line present at startup of both the lent and restored scenes is a pre-existing
scene-startup receipt, unrelated to the catalog refresh; no catalog failure or
watcher error appears in any capture.
