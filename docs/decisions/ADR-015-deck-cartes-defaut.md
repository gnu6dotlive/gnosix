# ADR-015 — Default Deck hand when no pin preference exists

- **Status:** accepted (V-006 follow-up, 2026-12-29: a fresh profile shows
  application cards in the Deck instead of only its module cards).
- **Keeps:** SUR-012 — no Settings page or control changes (21 pages /
  121 controls).

## Context

The Agnosix mockup starts its product Deck with an application hand (Files,
Terminal, Editor, Browser, Music, Chat) plus the round module controls and
the stash handle. The native Deck was honest but empty on a fresh profile:
without pins, only its three module cards were painted. `deck.json` or a
profile `pins` override is an explicit user choice; the first-run Deck had
no explicit choice to read.

## Decision

1. **`deck::default_pins(installed)`** fills the mockup's six roles from the
   installed catalogue, in this order:
   - Files — `FileManager`;
   - Terminal — `TerminalEmulator`;
   - Editor — `TextEditor` or `IDE`;
   - Browser — `WebBrowser`;
   - Music — `AudioPlayer` or `Player`;
   - Chat — `Chat` or `InstantMessaging`.
   Each role takes the first visible entry in the catalogue's id order,
   skipping an application already selected for an earlier role; a missing
   role simply leaves its slot out. The result is capped at six.
2. **Defaults apply only while no pin preference exists.** `load_deck_pins`
   reports whether the `deck.json` file is absent; an existing file —
   including one with `"pinned": []` — suppresses defaults. A profile with
   `pins: Some(list)` (including the empty list) also suppresses them.
   A profile with `pins: None` and no `deck.json` gets the default hand.
3. **Defaults are computed, not silently persisted.** The cards are built
   as pinned cards so drag/reorder/unpin work already applies to them. The
   first pin edit (`save_deck_pins`) takes the visible pinned cards as its
   baseline and writes the resulting explicit list to the profile or the
   pins store; a refusal leaves the defaults in place. Saving module
   changes while defaults are active records the displayed pins with the
   store so a restart keeps the same hand.
4. **Observability.** When the default hand is active the shell logs
   `GNOS_UX_DECK_PINS status=default source=catalog count=… pins=[…]` once
   per selection (and again if the installed catalogue changes it).
5. **Tests** (`deck::tests`): the roles and their order with duplicate-role
   entries skipped, the generic `Player` fallback, no repetition when one
   application answers several roles, and an empty selection when nothing
   matches.

## Consequences

- Nested Hyprland (`tools/nested-smoke.sh`, isolated XDG directories, no
  `deck.json`) shows five cards in `/usr/share/applications`:
  `GNOS_UX_DECK_PINS status=default source=catalog count=5
  pins=[com.mitchellh.ghostty.desktop;micro.desktop;google-chrome-beta.desktop;mpv.desktop;org.telegram.desktop.desktop]`
  and a Deck receipt with those pinned cards before the module controls
  and the stash handle (`rect=[725.5,974.0,18.0,48.0]`).
- Q9 v2 recapture at 916×1042 moves the Deck composition closer to the
  mockup; the full metric still fails (`mae=0.0877`, `changed=0.8035`,
  `luma=0.0927`) because the remaining gaps are the Bar, material, clock
  and different installed app names/icons; **C-001 stays open**.

## Amendement 2026-12-30 — rôles et replis alignés sur la main maquette

- **Rôles** : les six rôles gardent l’ordre et les noms de la main maquette
  (`Files`, `Terminal`, `Editor`, `Browser`, `Music`, `Chat`). Le rôle Files
  accepte `FileManager` et `FileTools` (catégorie d’aide des gestionnaires de
  fichiers) ; les autres gardent leurs catégories (`TerminalEmulator`,
  `TextEditor`/`IDE`, `WebBrowser`, `AudioPlayer`/`Player`,
  `Chat`/`InstantMessaging`).
- **Repli par nom usuel** : quand aucune entrée installée ne porte la
  catégorie d’un rôle, `default_pins` choisit la première entrée dont
  l’identifiant ou le nom correspond aux applications habituelles du rôle
  (Nautilus/Dolphin/Thunar/Files…, Kitty/Foot/Ghostty/Terminal…,
  Code/Micro/Vim/Text Editor…, Firefox/Chromium/Chrome/Helium…,
  Spotify/Mpv/Vlc…, Discord/Telegram/Slack…). Une correspondance par
  catégorie reste prioritaire sur un indice de nom ; un logiciel déjà choisi
  n’est jamais repris.
- **Joker** : la main maquette compte un septième emplacement (Joker
  `macro.focus-mode`) ; il reste hors main tant que l’autorité des macros
  n’est pas portée (V-008), comme pour l’onglet ★ Jokers de l’AppStack
  (ADR-019). La formule couvre donc les six rôles applicatifs.
- **Tests ajoutés** : `default_roles_cover_file_tools_and_mockup_names_without_categories`
  (FileTools + noms usuels sans catégories) et
  `default_roles_prefer_a_category_match_over_a_name_hint` (priorité de la
  catégorie). Preuve d’exécution : `docs/evidence/default-hand/` ; Q9 v2
  recapturée, les 15 états passent.

## Mise à jour 2026-12-30 — Joker et repli Fichiers (ADR-021)

- La main par défaut compte désormais le septième emplacement de la
  maquette : `joker:macro.focus-mode` (l’autorité des macros est portée par
  ADR-021). Elle compte six cartes applicatives + le Joker.
- Le rôle Fichiers accepte aussi la catégorie `Filesystem` en dernier
  recours (`FileManager`/`FileTools` d’abord), afin que les six rôles
  applicatifs restent remplis sur un catalogue minimal ; la grille de sept
  cartes native s’aligne alors sur celle de la maquette (Q9).
