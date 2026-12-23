# JDMS

Surveillance des températures d'un PC Windows. Workspace Rust, application Tauri v2, interface React + TypeScript, pont C# vers LibreHardwareMonitor. Dépôt public.

## Mappage des plugins

Marketplace : `jack6tm-studio`. Avant de créer ou de modifier un fichier, charger la skill de sa ligne et lire la référence indiquée. L'agent sert aux tâches dédiées à un seul sujet.

| Sujet | Fichiers | Skill | Référence | Agent |
|---|---|---|---|---|
| Architecture Rust | `core/`, `adapters/`, `apps/**/*.rs` | `frontend-architect:frontend-architect` | `tauri-desktop-architecture.md`, `tauri-desktop-patterns.md` | `frontend-architect:desktop-architect-tauri` |
| Architecture React | `apps/desktop/src/` | `frontend-architect:frontend-architect` | `react-architecture.md`, `react-patterns.md` | `frontend-architect:frontend-architect-react` |
| Écrans et accessibilité | `apps/desktop/src/**/view/`, `**/components/`, `core/theme/` | `ux-designer:ux-designer` | `react-ux.md` | `ux-designer:ux-designer-react` |
| Documentation Rust | `**/*.rs` | `doc-referent:doc-referent` | `rustdoc.md` | `doc-referent:rust-doc-expert` |
| Documentation TypeScript | `**/*.ts`, `**/*.tsx` | `doc-referent:doc-referent` | `tsdoc.md` | `doc-referent:tsdoc-expert` |
| Tests Rust | `**/tests/*.rs`, `core/test-support/` | `qa-test:qa-test` | `tauri-desktop.md` | `qa-test:qa-test-tauri-desktop` |
| Tests React | `**/*.test.ts`, `**/*.test.tsx`, `apps/desktop/e2e/` | `qa-test:qa-test` | `react.md` | `qa-test:qa-test-react` |
| Sécurité | `apps/service/`, `adapters/**/pipe-*`, `sensors-lhm/`, `installer/`, `capabilities/` | `security-auditor:security-auditor` | | `security-auditor:security-auditor` |
| Revue avant commit | tout le changement | `revue-code:revue-code` | `react-review.md` | `revue-code:relecteur-depot`, `revue-code:contre-verificateur` |
| Git | branche, commit, push | `git-referent:git-referent` | | `git-referent:git-referent` |

- Diagnostics Rust : plugin `rust-analyzer-lsp` (`claude-plugins-official`).
- Aucun plugin ne couvre le C# ni le service Windows : relecture renforcée sur ces parties.

### Enchaînement

1. Architecture, puis code avec ses tests et sa documentation dans la même modification.
2. Sécurité, si le changement touche une ligne « Sécurité » du tableau.
3. Revue.
4. Commit, après validation de la proposition par l'utilisateur.

## Architecture des dossiers

Hexagonale. Les dépendances vont toujours vers le centre : `apps` → `adapters` → `core/application` → `core/domain`. Un dossier est créé quand il reçoit son premier fichier, jamais à vide.

```
JDMS/
├── CLAUDE.md                              ce fichier
├── .claude/                               settings.local.json (non versionné)
├── .github/workflows/                     vérifications automatiques et publication
│
├── core/                                  LE MÉTIER ET SES PORTS
│   ├── domain/src/                        règles pures, par agrégat
│   │   ├── sensor/                        sensor.rs, sensor_id.rs, component.rs, quantity.rs
│   │   │   └── tests/                     sensor_id_tests.rs, quantity_tests.rs
│   │   ├── reading/                       reading.rs, availability.rs, validation.rs
│   │   │   └── tests/                     reading_tests.rs, validation_tests.rs
│   │   ├── alert/                         threshold.rs, severity.rs, trigger.rs, mute.rs
│   │   │   └── tests/                     threshold_tests.rs, severity_tests.rs,
│   │   │                                  trigger_tests.rs, mute_tests.rs
│   │   ├── history/                       bucket.rs, aggregator.rs, retention.rs
│   │   │   └── tests/                     aggregator_tests.rs, retention_tests.rs
│   │   └── time/                          utc_millis.rs, monotonic_millis.rs, moment.rs
│   │       └── tests/                     moment_tests.rs
│   ├── application/src/                   cas d'usage et ports, par fonction
│   │   ├── clock.rs                       port d'horloge, commun à tous
│   │   ├── monitoring/
│   │   │   ├── usecase/                   discover_sensors.rs, collect_readings.rs,
│   │   │   │                              get_snapshot.rs, select_source.rs
│   │   │   ├── port/                      sensor_source.rs, snapshot_publisher.rs
│   │   │   └── tests/                     un fichier par cas d'usage
│   │   ├── alerting/
│   │   │   ├── usecase/                   evaluate_alerts.rs, mute_alerts.rs
│   │   │   ├── port/                      alert_notifier.rs, status_indicator.rs
│   │   │   └── tests/                     un fichier par cas d'usage
│   │   ├── history/
│   │   │   ├── usecase/                   record_readings.rs, query_history.rs,
│   │   │   │                              compact_history.rs
│   │   │   ├── port/                      history_reader.rs, history_writer.rs
│   │   │   └── tests/                     un fichier par cas d'usage
│   │   └── settings/
│   │       ├── usecase/                   get_settings.rs, update_settings.rs
│   │       ├── port/                      settings_repository.rs, autostart.rs
│   │       └── tests/                     un fichier par cas d'usage
│   └── test-support/src/                  dépendance de test uniquement
│       ├── fakes/                         un faux adaptateur par port, dont l'horloge
│       ├── builders/                      sondes et mesures prêtes à l'emploi
│       └── contract/                      série de tests commune à toutes les sources
│
├── adapters/                              LA TECHNIQUE, UN DOSSIER PAR TECHNOLOGIE
│   ├── inbound/                           ils appellent le centre
│   │   ├── scheduler/                     minuterie, un fil par source
│   │   │   └── src/tests/                 cadence_tests.rs
│   │   └── pipe-server/                   canal nommé, côté service
│   │       ├── src/tests/                 access_tests.rs
│   │       └── tests/                     connection.rs
│   ├── outbound/                          le centre les appelle
│   │   ├── sensors-hp-wmi/                PC HP professionnels
│   │   │   ├── src/tests/                 mapper_tests.rs
│   │   │   └── tests/                     contract.rs, hardware.rs
│   │   ├── sensors-nvml/                  cartes NVIDIA
│   │   │   ├── src/tests/                 mapper_tests.rs
│   │   │   └── tests/                     contract.rs, hardware.rs
│   │   ├── sensors-lhm/                   tous les autres PC
│   │   │   ├── src/                       lancement, surveillance et lecture du pont
│   │   │   │   └── tests/                 parser_tests.rs, restart_policy_tests.rs
│   │   │   ├── tests/                     contract.rs, fake_bridge.rs, hardware.rs
│   │   │   └── bridge/                    pont C# : src/Jdms.Bridge/, tests/Jdms.Bridge.Tests/
│   │   ├── sensors-replay/                rejeu d'un relevé enregistré
│   │   │   ├── src/tests/                 reader_tests.rs
│   │   │   └── tests/                     contract.rs
│   │   ├── history-sqlite/                migrations/
│   │   │   ├── src/tests/                 row_mapper_tests.rs
│   │   │   └── tests/                     persistence.rs, migrations.rs
│   │   ├── settings-file/
│   │   │   ├── src/tests/                 format_tests.rs
│   │   │   └── tests/                     file.rs
│   │   ├── system-clock/
│   │   │   └── src/tests/                 clock_tests.rs
│   │   └── pipe-client/                   canal nommé, côté application
│   │       ├── src/tests/                 reconnect_tests.rs
│   │       └── tests/                     contract.rs
│   └── pipe-protocol/                     messages communs aux deux côtés du canal
│       └── src/tests/                     codec_tests.rs, version_tests.rs
│
├── apps/                                  LES EXÉCUTABLES, QUI ASSEMBLENT LE TOUT
│   ├── diagnostic/src/                    main.rs, composition.rs, anonymizer.rs
│   │   └── tests/                         anonymizer_tests.rs
│   ├── service/src/                       main.rs, composition.rs, hardening.rs, inbound/
│   │   └── tests/                         lifecycle_tests.rs
│   └── desktop/
│       ├── src-tauri/
│       │   ├── capabilities/              droits de la fenêtre, au plus juste
│       │   └── src/                       main.rs, composition.rs
│       │       ├── inbound/               commands/, tray_menu.rs, window_events.rs
│       │       │   └── tests/             commands_tests.rs, tray_menu_tests.rs
│       │       └── outbound/              notifier.rs, tray_icon.rs, icon_renderer.rs,
│       │           │                      autostart.rs, live_publisher.rs
│       │           └── tests/             icon_renderer_tests.rs
│       ├── src/                           interface React, le test à côté du fichier testé
│       │   ├── core/                      ipc/, query/, router/, theme/
│       │   ├── features/                  overview/, history/, settings/
│       │   │                              chacun : api/, model/, hooks/, view/, components/
│       │   ├── shared/                    components/, hooks/, models/, utils/
│       │   └── tests/                     setup.ts, mocks/, fixtures/, utils/
│       └── e2e/                           smoke/, journeys/
│
├── fixtures/                              captures/ (anonymisées), synthetic/, contract/
└── installer/                             hooks.nsh, driver/, licenses/
```

### Où ranger un nouvel élément

| Élément | Emplacement |
|---|---|
| Nouvelle marque ou nouveau capteur | un dossier dans `adapters/outbound/`, une ligne dans `composition.rs` |
| Nouvelle règle d'alerte | `core/domain/src/alert/` |
| Nouvelle action de l'utilisateur | un fichier dans `core/application/src/<fonction>/usecase/` |
| Nouveau besoin technique | un port dans `core/application`, puis un adaptateur |
| Nouvel écran | un dossier dans `apps/desktop/src/features/` |
| Nouveau message du canal | `adapters/pipe-protocol/`, plus un exemple dans `fixtures/contract/` |
| Nouvelle colonne en base | un fichier numéroté dans `migrations/`, jamais une modification d'un ancien |

### Niveaux de test

| Niveau | Emplacement | Exigences |
|---|---|---|
| Unitaire | `src/**/tests/`, `*.test.ts(x)` | ni disque, ni Windows, ni horloge réelle |
| Intégration | `tests/` de chaque adaptateur | vrai SQLite, vrai canal nommé, sans droits admin |
| Matériel | `tests/hardware.rs` | vraie machine, option `hardware-tests`, à la demande |
| Parcours | `apps/desktop/e2e/` | application lancée, sondes simulées |

## Règles du projet qui priment sur les plugins

- **`core/` ne dépend ni de Windows, ni de Tauri, ni de SQLite.** Tous les ports sont dans `core/application`. Le découpage `core` / `features` / `shared` des plugins ne vaut que pour React.
- **RustDoc en anglais**, dans le style de [Rust by Example](https://doc.rust-lang.org/rust-by-example/meta/doc.html) : une phrase de résumé, une prose courte avec des liens vers les éléments cités, `# Examples` exécuté par `cargo test`, `# Errors` si la fonction renvoie un `Result`. Ni `# Arguments` ni `# Returns`. Pas de `# Author`. Rien sur les champs, les constantes et les tests.
- **Aucun commentaire** en tête de fichier ni dans le corps des fonctions.
- **Tests unitaires obligatoires** pour chaque fichier de `core/`. Noms en Rust : `should_<résultat>_when_<situation>`, tout en minuscules.
- **Langues** : identifiants, noms de fichiers et documentation du code en anglais, textes affichés en français.
- **Volet Spring Boot des plugins** : sans objet ici.
- **Mémoire des agents** : ne rien écrire dans `.claude/agent-memory/` sans accord explicite.

## Git

- Branche de base : `dev`. Versions publiées : `production`.
- Branches de travail : `feat_<contexte>` ou `fix_<contexte>`, en minuscules et `snake_case`.
- Jamais de nom de machine ou d'utilisateur, de numéro de série ni de secret dans un fichier versionné.

## Commandes

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
