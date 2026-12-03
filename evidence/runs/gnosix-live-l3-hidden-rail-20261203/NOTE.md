# Live run L3 (2026-12-03 07:03–07:13 EST)

**Setup:**

- The scene was release build `def24cf0…` of `0d563f4`: main `3dffc38` plus
  the hidden-rail fix, merged as #20. It had the `component-lab`,
  `r12-production-client`, `r13-production-client` and
  `indicator-production-client` features and ran with `--review-native-rail`.
- The authority was built from the same commit and run by the real
  `in-gnu-os-profiles.service` through a runtime drop-in pointing at empty
  stores. First boot provisioned the seed's hover-revealed Bar on the left.
- The author used the pointer only; the keyboard layout was not written.
- Afterwards:
  - the live scene was restored (`4e458df2…`);
  - the unit configuration was unchanged;
  - the real stores were byte-identical;
  - the keyboard layout was as before, and the author confirmed accented
    typing.

## Observed (OBSERVED, author's live session)

- **H1.** With the rail hidden, only the thin frame showed at the left edge,
  with no strip. This was the defect L2-bis saw (R1).
- **H2.** The rail appeared at the left edge with its modules. It hid on
  leaving and left only the thin frame.
- **H3.** With the pointer moved into a status popout, the rail and the
  popout both stayed.
- **H4.** "Open settings" opened Settings (`page=audio`, then
  `page=bluetooth`). With the pointer in the middle of Settings, the rail
  stayed, and Settings stood joined to the frame.
- **H5.** After Settings closed, the rail hid with the pointer away
  (`zone=0` about 0.3 s after `state=closed`), with no strip.
- **H6.** H1 and H2 held on the other output too.

## Noted, not a failure

- **A brief release when Settings opens from a popout.** Both times, the
  reservation dropped to `zone=0` for one frame and came straight back to
  `zone=44`:
  - 07:10:48.934 → .947
  - 07:12:48.922 → .928
- This is the moment the popout has gone in and Settings has not yet come
  out. Windows may be laid out twice there. The author reported nothing
  visible.
