# Monorok Industry-First Primitive Examples (`v0.21.0`)

**65 standalone, zero-`unsafe` walkable Rust examples** — one for every Industry-First Primitive shipped in **[Monorok Engine v0.21.0](https://github.com/SamKeightley/Monorok)**.

Every example uses `#![forbid(unsafe_code)]`, depends solely on `monorok`, and supports two execution modes out of the box:

- **Interactive `1600×1000` 3D Walk-Around + `512×512` PBR + 3D Spatial Audio Mode:**
  ```bash
  cargo run --release --example prim_13_kirchhoff_grid_solver
  ```
  - **Walk & Fly Anywhere:** `WASD` / `Arrows` + `Q`/`E` + `V` (Grounded Walk vs 6-DOF Free-Fly) + `Shift` Sprint + `Right-Mouse` / `Tab` `360°` mouselook + `Scroll` zoom + `R` reset camera.
  - **Live Environmental & Post-FX Controls:** `Y` Art Style (`Physical`, `PainterlyKuwahara`, `PhysicalCelInk`, `RetroBlueNoiseDither`), `M` Weather (`Clear`, `GoldenHour`, `OvercastFog`, `HeavyRain`, `Thunderstorm`, `SnowBlizzard`), `T` Tonemap, `[ / ]` Live Sun Sweep, `F` 3D Sonar Wavefront Ping, `H` Toggle HUD, `F12` Live Studio.
  - **`512×512` 7-Mip PBR Textures & 3D WASAPI Sound:** Every example automatically upgrades laboratory floors, stone, timber, and metallic test apparatus with `512×512` `Albedo + Tangent-Space Normal + Metallic/Roughness` maps (`gHiResPbrArray`) alongside a 3D spatialized acoustic lab soundscape and physical footsteps.
- **Deterministic Headless Verification Mode (`< 20 ms`, CI-ready):**
  ```bash
  cargo run --release --example prim_13_kirchhoff_grid_solver -- --headless
  ```

---

## Complete Primitive Example Index (`#01` – `#65`)

### I. Causal Time, Debugging & Self-Healing (`7`)

| # | Example Target | Engine Primitive | Spec | What It Demonstrates |
|---:|---|---|---|---|
| `01` | `prim_01_multiverse_engine` | `monorok::MultiverseEngine` | `DET-005` | Forks 3 coexisting `(World, PhysicsWorld)` timelines in parallel, renders translucent alternate-reality ghosts, and collapses onto a chosen timeline with zero asset reloads. |
| `02` | `prim_02_holographic_flight_recorder` | `monorok_replay::HolographicFlightRecorder` | `DET-006` | Records 180 ticks of gameplay + GPU breadcrumbs into a `< 512 KiB` `.mrkflight` capsule and scrubs anchor keyframes via `FlightScrubber`. |
| `03` | `prim_03_temporal_hot_reload` | `monorok::TemporalHotReloadSession` | `DET-008` | Re-simulates 45 ticks of historical player inputs under a newly edited jump impulse in microseconds, rendering Old-vs-New 3D trajectory arcs. |
| `04` | `prim_04_inverse_timeline_solver` | `monorok::InverseTimelineSolver` | `DET-009` | Solves for the exact initial 3D launch velocity required to bounce a rigid sphere off a floor into a target bullseye across parallel timelines. |
| `05` | `prim_05_counterfactual_minimizer` | `monorok_replay::CounterfactualMinimizer` | `DET-007` | Applies parallel Andreas Zeller `ddmin` delta-debugging to strip 7 innocent bystanders from an 8-entity `.mrkflight` bug down to the single culprit. |
| `06` | `prim_06_invariant_swarm_prover` | `monorok::InvariantSwarmProver` | `DET-010` | Explores reachable movement trajectories across CPU cores with a `65,536`-bit novelty bitmap to verify `NoNaNOrInfiniteState` and `KeepWithinBounds`. |
| `07` | `prim_07_transactional_tick_sandbox` | `monorok::TransactionalTickSandbox` | `RES-003` | Catches an injected `f32::NAN` mod fault mid-tick, rolls back `T -> T-1`, quarantines the faulty domain, seals a `< 128 KiB` incident capsule, and re-commits `T`. |

### II. Unified SI Matter, Collapse & Power Grids (`6`)

| # | Example Target | Engine Primitive | Spec | What It Demonstrates |
|---:|---|---|---|---|
| `08` | `prim_08_physical_substance` | `monorok_core::PhysicalSubstance` | `PHY-010 · REN-H02 · AUD-009` | Derives Maxwell complex-IOR PBR materials, longitudinal wave speeds `c_L`, and 48 kHz modal impact PCM audio from single SI material tensors. |
| `09` | `prim_09_entropy_sharc_grid` | `monorok_core::EntropySharcGrid` | `PHY-011 · REN-H11` | Triggers Biot thermal-shock Voronoï shatter + steam VFX by cold-water quenching `920 K` tempered glass, alongside Draper-point Planck blackbody GI on steel. |
| `10` | `prim_10_structural_equilibrium_graph` | `monorok_physics::StructuralEquilibriumGraph` | `PHY-014` | Keeps a `1.14 MN` bridge static at `293 K` (`inv_mass = 0`), then superheats one steel pillar to `1,480 K` to trigger progressive Euler-buckling domino collapse. |
| `11` | `prim_11_chrono_surface_history` | `monorok_core::ChronoSurfaceHistory` | `REN-H16` | Evolves `STRUCTURAL_STEEL` across Archard mirror burnishing, `500 K` golden straw, `545 K` temper violet, `590 K` temper blue, and `960 K` magnetite scale. |
| `12` | `prim_12_sparse_brick_csg` | `monorok_render::procedural_csg::SparseBrickCsgVolume` | `REN-H12` | Fuses a concrete bunker wall in `8×8×8` sparse SDF bricks and carves a smooth Dual Surface-Nets breach portal rebuilding only dirty bricks. |
| `13` | `prim_13_kirchhoff_grid_solver` | `monorok_core::KirchhoffGridSolver` | `PHY-015` | Contrasts a dielectric oak plank against a steel crowbar shorting `240 V` busbars — solving rail brownout sag, `EntropySHARC` Joule heat, arc VFX, and $I^2 t$ breaker trip. |

### III. Wave Transport, Spectrum & Transient Lidar (`4`)

| # | Example Target | Engine Primitive | Spec | What It Demonstrates |
|---:|---|---|---|---|
| `14` | `prim_14_wave_field_probes` | `monorok_core::GpuWaveProbeQuery` | `REN-H10 · AUD-011` | Evaluates photometric stealth illuminance (`lux`), 3-bounce Sabine `RT60`, and bore-sight radar range inside a concrete vault vs an open courtyard. |
| `15` | `prim_15_diegetic_spectrum_field` | `monorok_core::DiegeticSpectrumField` | `REN-H13 · AUD-013` | Computes `450 MHz` UHF Faraday-cage attenuation across an `8 mm` steel bulkhead and restores squad radio SNR via Fresnel-Kirchhoff aperture diffraction. |
| `16` | `prim_16_confocal_nlos_scanner` | `monorok_core::ConfocalNlosScanner` | `REN-H14` | Captures 3-bounce picosecond transient histograms off a diffuse relay wall to localize a hidden target around a `90°` blind corner via confocal backprojection. |
| `17` | `prim_17_causal_wave_bus` | `monorok_core::CausalWaveBus` | `AUD-012 · PHY-012` | Propagates finite-velocity `343 m/s` blast wavefronts and analytical `Mach 2.57` supersonic ballistic Mach cones (`sin(mu) = 1 / M`). |

### IV. Procedural Aeroacoustics & Solid Seismology (`2`)

| # | Example Target | Engine Primitive | Spec | What It Demonstrates |
|---:|---|---|---|---|
| `18` | `prim_18_aeroacoustic_synth` | `monorok_audio::AeroAcousticSynth` | `AUD-014` | Synthesizes zero-asset Strouhal vortex whistles (`6 mm` katana vs `85 mm` maul) and cracked-doorway Rossiter/Helmholtz wind howling. |
| `19` | `prim_19_lithic_wave_network` | `monorok_audio::LithicWaveNetwork` | `AUD-015 · AI-008` | Routes `5,110 m/s` solid-borne P-waves through steel decks (`15×` faster than air), proves snow acoustic decoupling, and triangulates footsteps via 3-sensor TDOA. |

### V. Embodied AI, Retinal & Chemosensory Perception (`6`)

| # | Example Target | Engine Primitive | Spec | What It Demonstrates |
|---:|---|---|---|---|
| `20` | `prim_20_epistemic_belief_world` | `monorok_ecs::EpistemicBeliefWorld` | `ENT-013 · AI-006` | Maintains a `< 4 KiB` non-cheating NPC belief snapshot with stale memory ghosts and Gaussian KL-divergence surprise when a guarded relic is relocated. |
| `21` | `prim_21_perceptual_salience_cortex` | `monorok_ai::PerceptualSalienceCortex` | `AI-009 · REN-H15` | Evaluates Weber-Fechner snow camouflage vs dark silhouettes alongside a `250 m` Cook-Torrance GGX sniper scope solar glint (`> 15,000 nits`). |
| `22` | `prim_22_chemosensory_plume_field` | `monorok_core::ChemosensoryPlumeField` | `AI-010 · PHY-016` | Steps a `Q16.16` 3-layer gas/scent/smoke field proving downwind scent tracking, crawl-vs-stand buoyancy survival, and sealed-vault `O2` fire starvation. |
| `23` | `prim_23_predictive_motor_cortex` | `monorok_physics::PredictiveMotorCortex` | `ANIM-007 · PHY-013` | Runs parallel short-horizon `LIPM` Model-Predictive Control adapting stride length on snow, spine lean under `28 kg` asymmetric cargo, and wounded-leg limping. |
| `24` | `prim_24_perceptual_lod_scheduler` | `monorok_ecs::PerceptualLodScheduler` | `ENT-012` | Fuses optical coverage and doorway portal audibility so occluded-but-audible threats run at `60 Hz` while distant silent crowds drop to `1 Hz`. |
| `25` | `prim_25_adversarial_scene_compiler` | `monorok::AdversarialSceneCompiler` | `AI-007 · TOOL-007` | Co-evolves cover geometry and sentry cones across `JobPool` to synthesize a `.mrks` arena guaranteeing an unspotted flank while punishing center rushes. |

### VI. Subgraph Rollback, Q16 Lockstep & Save Algebra (`4`)

| # | Example Target | Engine Primitive | Spec | What It Demonstrates |
|---:|---|---|---|---|
| `26` | `prim_26_causal_island_rollback` | `monorok_net::CausalIslandRollbackSession` | `NET-005` | Reconciles a late remote input in a `100`-body open world by rolling back and splicing `< 5%` of dynamic bodies inside the Butterfly Influence Cone. |
| `27` | `prim_27_isomorphic_compute_field` | `monorok_core::IsomorphicComputeField` | `DET-011 · NET-006` | Proves bit-for-bit identical `FNV-64` cellular hazard digests between `1`-thread and `8`-thread `Q16.16` integer lockstep runs (`0` IEEE-754 floats). |
| `28` | `prim_28_precognitive_streamer` | `monorok_scene::PrecognitiveStreamer` | `AST-010 · REN-M11` | Rolls out 6 speculative player-intent branches at a `90°` T-junction to prefetch lateral corridor sectors and `VSM` shadow pages `1.8 s` before turning. |
| `29` | `prim_29_homomorphic_save_journal` | `monorok_scene::HomomorphicSaveJournal` | `SER-004` | Restores a `< 8 KiB` landmark-anchored `.mrksave` onto a patched map where the vault room moved `+4.7 m`, rotated `90°`, and thickened its table by `40 cm`. |

### VII. Horizon-5 (`v18.0`): Phase Change, `SIM(3)` Portals, Relativity, Forensics, Ecology & Balance Proofs (`12`)

Every Horizon-5 example is structured as an interactive **4-Beat Kishōtenketsu 3D Chamber** (*Ki* Baseline -> *Shō* Contrast -> *Ten* Coupled Twist -> *Ketsu* **`[G]` / `[Enter]`** Live Experiment Trigger with pre-attentive optical & 3D acoustic Dual-Signifiers):

| # | Example Target | Engine Primitive | Spec | What It Demonstrates |
|---:|---|---|---|---|
| `30` | `prim_30_phase_change_continuum` | `monorok_core::PhaseChangeContinuum` | `PHY-017` | Solves Stefan `273.15 K` fusion plateaus, molten water slumping & `77 K` cryo recrystallization, and `> 80 kPa` sealed-chamber steam hatch blowouts (`[G]` cycle). |
| `31` | `prim_31_galvanic_corrosion_cell` | `monorok_core::GalvanicCorrosionCell` | `PHY-018` | Contrasts seawater Faraday pitting of bare copper-coupled steel against `100%` sacrificial zinc cathodic protection + `24 V` `H2` electrolysis (`[G]` brine surge). |
| `32` | `prim_32_triboelectric_charge_field` | `monorok_core::TriboelectricChargeField` | `PHY-019` | Builds frictional volcanic-ash static charge with corona crackle Dual-Signifiers until firing a `45 kPa` altitude-scaled Paschen lightning arc (`[G]` ash squall). |
| `33` | `prim_33_metric_portal_manifold` | `monorok_scene::MetricPortalManifold` | `PHY-020 · REN-H17` | Traverses `SIM(3)` scale-changing portals (`m' = s^3 m`, `f' = f / s`) alongside multi-hop `TLAS` ray continuation (`[G]` loop sphere). |
| `34` | `prim_34_causal_lightcone_relativity` | `monorok_core::CausalLightconeRelativity` | `DET-012 · REN-H18` | Visualizes past-lightcone retarded ghosts, Lorentz clock dilation, and relativistic Doppler shift across `c_eff = 16 / 32 / 120 m/s` (`[G]` cycle `c_eff`). |
| `35` | `prim_35_forensic_causal_graph` | `monorok_ai::ForensicCausalGraph` | `AI-011` | Inverts Newton cooling curves, volatile boot-mud scuffs, and `82 K` cryo-shatter locks to reconstruct exact crime-scene chronology (`[G]` step clues). |
| `36` | `prim_36_memetic_gossip_network` | `monorok_ai::MemeticGossipNetwork` | `AI-012` | Proves `-9 dB` Faraday steel-bunker isolation, 2-hop hearsay uncertainty inflation, and spoofed `450 MHz` radio patrol luring (`[G]` spoof radio). |
| `37` | `prim_37_geomorphic_erosion_field` | `monorok_scene::GeomorphicErosionField` | `PHY-021 · REN-M12` | Scours soft alluvial silt `> 5×` faster than resistant basalt spires during monsoon storms while growing downstream deltas (`[G]` cloudburst). |
| `38` | `prim_38_phototropic_biome_field` | `monorok_scene::PhototropicBiomeField` | `REN-H19 · AI-013` | Contrasts `SHARC`-lit meadow growth against roof-shadow moss succession + windward Rothermel wildfire & ash regrowth (`[G]` spark / rain). |
| `39` | `prim_39_photoelastic_stress_optics` | `monorok_core::PhotoelasticStressOptics` | `REN-H20 · AUD-016` | Renders Michel-Lévy rainbow birefringence fringes and Kaiser/Voight pre-rupture creak acceleration on a loaded glass span (`[G]` add load). |
| `40` | `prim_40_chrono_acoustic_echo_tomography` | `monorok_audio::ChronoAcousticEchoTomography` | `AUD-017 · AI-014` | Classifies porous snow, seasoned oak, and structural steel in low light via `Z = rho * c_L` time-of-flight biosonar echoes (`[G]` clap scan). |
| `41` | `prim_41_symplectic_contract_synthesizer` | `monorok::SymplecticContractSynthesizer` | `DET-013 · TOOL-008` | Runs parallel Raider/Speedrunner/Ghost rollouts on `JobPool` to catch a `1.3 m` wall skip and certify the `3.8 m` patch (`[G]` toggle patch). |

### VIII. Horizon-6 (`v19.0`): Electromagnetism, Cavitation, Mirages, Phononic Cloaks, Retinal Vision, Theory-of-Mind & Morphogenesis (`12`)

| # | Example Target | Engine Primitive | Spec | What It Demonstrates |
|---:|---|---|---|---|
| `42` | `prim_42_lorentz_eddy_brake_field` | `monorok_core::LorentzEddyBrakeField` | `PHY-022` | Contactless Faraday–Lenz copper eddy braking + Joule heating vs ceramic free-fall and ferromagnetic Kelvin pull (`[G]` cycle Tesla). |
| `43` | `prim_43_piezo_mechano_electric_coupler` | `monorok_core::PiezoMechanoElectricCoupler` | `PHY-023` | Direct quartz mechanical-to-voltage gate harvesting (`> 300 V`) and converse `28.4 kHz` ultrasonic eigenmode shatter (`[G]` drop anvil). |
| `44` | `prim_44_bernoulli_cavitation_wake` | `monorok_core::BernoulliCavitationWake` | `PHY-024 · AUD-018` | Depth-dependent silent submarine RPM thresholds, Rayleigh–Plesset cavitation sonar shriek, and `95 m/s` supercavitation (`[G]` cycle regime). |
| `45` | `prim_45_mirage_refractive_gradient` | `monorok_core::MirageRefractiveGradient` | `REN-H21` | Eikonal curved ray tracing through `+65 K` hot-basalt inferior mirages, arctic looming, and dense `SF6` gas lenses (`[G]` cycle gradient). |
| `46` | `prim_46_granular_jamming_vault` | `monorok_core::GranularJammingVault` | `PHY-025` | `30 m` Janssen silo floor-pressure saturation, seismic-hammer rubble arch unjamming, and Bagnold dilatant quicksand (`[G]` hammer blow). |
| `47` | `prim_47_phononic_bandgap_metamaterial` | `monorok_audio::PhononicBandgapMetamaterial` | `AUD-019` | Passive periodic stone colonnade silencing the `343 Hz` Bragg alarm stop-band (`> 26 dB`) while passing `140 Hz` voice (`[G]` slide pitch). |
| `48` | `prim_48_scotopic_photopigment_retina` | `monorok_ai::ScotopicPhotopigmentRetina` | `AI-015 · REN-H22` | `655 nm` deep-red map light sparing `> 94%` rod rhodopsin vs campfire bleaching and `18,000 lux` flashbang scotoma (`[G]` cycle light). |
| `49` | `prim_49_pavlovian_threat_conditioner` | `monorok_ai::PavlovianThreatConditioner` | `AI-016` | Unreinforced pebble habituation alongside Rescorla–Wagner conditioned bell fear & harmless bell-only feints (`[G]` ring feint bell). |
| `50` | `prim_50_theory_of_mind_deception_planner` | `monorok_ai::TheoryOfMindDeceptionPlanner` | `AI-017` | 2nd-order recursive belief planner planting an East decoy after stepping on glass and flanking `180°` via the West arch (`[G]` toggle leak). |
| `51` | `prim_51_turing_morphogenesis_shader` | `monorok_scene::TuringMorphogenesisShader` | `REN-H23` | Live 2D Gray–Scott reaction–diffusion PDE growing mitosis spots, coral frost dendrites, and golden lichen PBR maps (`[G]` step PDE). |
| `52` | `prim_52_kolmogorov_procedural_seed_oracle` | `monorok_core::KolmogorovProceduralSeedOracle` | `DET-014 · AST-011` | Collision-free 4-round 64-bit Feistel bijection evaluating Keplerian star sectors across parsecs & epochs in `O(1)` (`0` RAM) (`[G]` warp). |
| `53` | `prim_53_ergodic_information_camouflage` | `monorok_ai::ErgodicInformationCamouflage` | `AI-018 · REN-H24` | Chromatophore active camouflage vanishing at rest, shimmering on `7 m/s` tile sprints, and collapsing on EMP power loss (`[G]` cycle state). |

### IX. Space Wave (`v20.0`): Symplectic Astrodynamics, Spin-Gravity, Vacuum Radiators, Cryo Stealth & Deep-Space Comms (`12`)

| # | Example Target | Engine Primitive | Spec | What It Demonstrates |
|---:|---|---|---|---|
| `54` | `prim_54_symplectic_orbital_propagator` | `monorok_core::SymplecticOrbitalPropagator` | `ASTRO-001 · PHY-026` | 4th-order Yoshida symplectic N-body orbits (`|dE/E0| < 1e-8`), `L4/L5` Trojan relays, and `LEO -> GEO` Hohmann burns (`[G]` fire burn). |
| `55` | `prim_55_nested_inertial_frame_bridge` | `monorok_core::NestedInertialFrameBridge` | `ASTRO-002 · PHY-027` | Zero-jitter `1 AU` `f64 -> f32` cabin frame with `3 RPM` `1.0 g` centrifugal gravity, spinward Coriolis throws, and `+2g` helm lurch (`[G]` cycle). |
| `56` | `prim_56_rcs_control_allocation_matrix` | `monorok_core::RcsControlAllocationMatrix` | `ASTRO-003 · PHY-028` | Silent reaction-wheel slews and constrained 6-DOF thruster re-trimming under heavy salvage CoM shifts & severed nozzles (`[G]` sever pod). |
| `57` | `prim_57_choked_blowdown_hull_breach` | `monorok_core::ChokedBlowdownHullBreach` | `ASTRO-004 · PHY-029 · AUD-020` | Sonic choked hull decompression thrust (`-4.6 kN`) and `0 Pa` airborne vacuum silence leaving only mag-boot hull conduction (`[G]` seal bulkhead). |
| `58` | `prim_58_stefan_boltzmann_radiator_loop` | `monorok_core::StefanBoltzmannRadiatorLoop` | `ASTRO-005 · PHY-030` | `180 m²` `T^4` graphene radiator wings rejecting `2.2 MW` reactor heat vs combat-retracted thermal SCRAM countdown (`[G]` retract wings). |
| `59` | `prim_59_cryo_bolometric_space_stealth` | `monorok_ai::CryoBolometricSpaceStealth` | `ASTRO-006 · AI-019` | `24 K` liquid-$H_2$ forward shadow shield (`< 165 km` IRST range) vs `920 K` exposed aft radiators (`> 240,000 km` flare!) (`[G]` yaw ship). |
| `60` | `prim_60_sutton_graves_aerocapture_sheath` | `monorok_core::SuttonGravesAerocaptureSheath` | `ASTRO-007 · PHY-031` | Mach-24 `62 km` atmospheric aerocapture convective heating, PICA-X pyrolysis ablation, and `> 2.2 GHz` plasma RF blackout (`[G]` step corridor). |
| `61` | `prim_61_whipple_hypervelocity_spall` | `monorok_core::WhippleHypervelocitySpall` | `ASTRO-008 · PHY-032` | Christiansen spaced Whipple bumper vaporizing a `10.5 km/s` slug that perforates heavier solid armor + Gabbard debris pinch (`[G]` toggle speed). |
| `62` | `prim_62_magnetospheric_radiation_belt` | `monorok_core::MagnetosphericRadiationBelt` | `ASTRO-009 · RES-004` | `30 cm` hydrogen-rich water shelter beating bare steel Bremsstrahlung X-rays + 2-of-3 `TMR` cosmic-ray bit-flip scrubbing (`[G]` CME storm). |
| `63` | `prim_63_electrodynamic_tether_gravity_grad` | `monorok_core::ElectrodynamicTetherGravityGrad` | `ASTRO-010 · PHY-033` | Roche limit tidal disintegration and a `5 km` `I x B` skyhook switching between `+31 kW` power harvest and propellantless boost (`[G]` flip busbar). |
| `64` | `prim_64_photon_sail_radiation_pressure` | `monorok_core::PhotonSailRadiationPressure` | `ASTRO-011 · PHY-034` | `99.8%` dielectric photon sail riding a `5 GW` pushing laser safely vs micrometeoroid-pitted mirror vaporization (`[G]` cycle sail). |
| `65` | `prim_65_relativistic_deep_space_comms` | `monorok_ai::RelativisticDeepSpaceComms` | `ASTRO-012 · NET-007` | Un-interceptable `1,550 nm` tight-beam laser packets crossing `250 s` Earth-to-Mars light delay while remote probes run contingencies (`[G]` step clock). |
