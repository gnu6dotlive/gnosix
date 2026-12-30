# V-009 — ombres Ivory aux alphas de la maquette (2026-12-30)

`theme::resolve_for` mappe désormais les trois jetons d’ombre sombres vers
les valeurs `tokens.js` Ivory : `rgba(60,48,30,.22)` (`shadow-card`, alpha
`0x38`), `.30` (`shadow-held`, `0x4d`), `.14` (`shadow-key`, `0x24`), au lieu
de conserver les alphas sombres 0.35/0.45/0.30. Test
`ivory_shadow_tokens_use_the_mockups_warm_umber_and_alphas`.

Q9 `ivoire` recapturé : pleine image **pass** (`mae=0.009915`,
`changed=0.035265`, `luma=0.009527`), rail **pass** (`0.008783`/`0.027271`/
`0.008779`) ; `changed` s’améliore (0.0427 → 0.0353), `mae`/`luma` restent
sous les seuils.
