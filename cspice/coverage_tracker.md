# CSPICE wrapper coverage

Of the 651 functions in the [NAIF N0067 index](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/index.html), **156** have public Rust wrappers, **10** are exposed as Rust constants, **13** are used only internally, **418** are unimplemented, and **54** are unplanned.

Each function appears under its primary subsystem. C names link to NAIF documentation. Rust names link to definitions in `cspice`. Raw bindings in `cspice-sys` alone do not count as implementations. **Unplanned** marks functions intentionally excluded from the safe API. **Unimplemented** marks other gaps in coverage.

## SPK — Ephemerides

| C function | Status |
| --- | --- |
| [`azlcpo_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/azlcpo_c.html) | Implemented — [`SpkOps::azimuth_elevation`](src/spk.rs#L479) |
| [`ltime_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ltime_c.html) | Implemented — [`SpkOps::light_time`](src/spk.rs#L306) |
| [`spk14a_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spk14a_c.html) | Unimplemented |
| [`spk14b_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spk14b_c.html) | Unimplemented |
| [`spk14e_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spk14e_c.html) | Unimplemented |
| [`spkacs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkacs_c.html) | Implemented — [`SpkOps::aberration_corrected_state`](src/spk.rs#L524) |
| [`spkapo_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkapo_c.html) | Implemented — [`SpkOps::apparent_position`](src/spk.rs#L558) |
| [`spkapp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkapp_c.html) | Unimplemented |
| [`spkaps_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkaps_c.html) | Implemented — [`SpkOps::apparent_state`](src/spk.rs#L587) |
| [`spkcls_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcls_c.html) | Unimplemented |
| [`spkcov_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcov_c.html) | Implemented — [`SpkOps::coverage`](src/spk.rs#L211) |
| [`spkcpo_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcpo_c.html) | Implemented — [`SpkOps::constant_position_observer`](src/spk.rs#L333) |
| [`spkcpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcpt_c.html) | Implemented — [`SpkOps::constant_position_target`](src/spk.rs#L368) |
| [`spkcvo_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcvo_c.html) | Implemented — [`SpkOps::constant_velocity_observer`](src/spk.rs#L403) |
| [`spkcvt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcvt_c.html) | Implemented — [`SpkOps::constant_velocity_target`](src/spk.rs#L440) |
| [`spkez_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkez_c.html) | Implemented — [`SpkOps::easy_reader`](src/spk.rs#L102) |
| [`spkezp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkezp_c.html) | Implemented — [`SpkOps::easy_position`](src/spk.rs#L132) |
| [`spkezr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkezr_c.html) | Implemented — [`SpkOps::easier_reader`](src/spk.rs#L162) |
| [`spkgeo_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkgeo_c.html) | Implemented — [`SpkOps::geometric_state`](src/spk.rs#L231) |
| [`spkgps_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkgps_c.html) | Implemented — [`SpkOps::geometric_position`](src/spk.rs#L257) |
| [`spklef_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spklef_c.html) | Unimplemented |
| [`spkltc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkltc_c.html) | Implemented — [`SpkOps::light_time_corrected_state`](src/spk.rs#L624) |
| [`spkobj_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkobj_c.html) | Implemented — [`SpkOps::objects`](src/spk.rs#L196) |
| [`spkopa_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkopa_c.html) | Unimplemented |
| [`spkopn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkopn_c.html) | Unimplemented |
| [`spkpds_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkpds_c.html) | Unimplemented |
| [`spkpos_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkpos_c.html) | Implemented — [`SpkOps::position`](src/spk.rs#L72) |
| [`spkpvn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkpvn_c.html) | Unimplemented |
| [`spksfs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spksfs_c.html) | Unimplemented |
| [`spkssb_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkssb_c.html) | Implemented — [`SpkOps::barycentric_state`](src/spk.rs#L284) |
| [`spksub_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spksub_c.html) | Unimplemented |
| [`spkuds_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkuds_c.html) | Unimplemented |
| [`spkuef_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkuef_c.html) | Unimplemented |
| [`spkw02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw02_c.html) | Unimplemented |
| [`spkw03_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw03_c.html) | Unimplemented |
| [`spkw05_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw05_c.html) | Unimplemented |
| [`spkw08_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw08_c.html) | Unimplemented |
| [`spkw09_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw09_c.html) | Unimplemented |
| [`spkw10_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw10_c.html) | Unimplemented |
| [`spkw12_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw12_c.html) | Unimplemented |
| [`spkw13_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw13_c.html) | Unimplemented |
| [`spkw15_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw15_c.html) | Unimplemented |
| [`spkw17_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw17_c.html) | Unimplemented |
| [`spkw18_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw18_c.html) | Unimplemented |
| [`spkw20_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw20_c.html) | Unimplemented |
| [`stelab_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/stelab_c.html) | Implemented — [`SpkOps::stellar_aberration`](src/spk.rs#L658) |
| [`stlabx_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/stlabx_c.html) | Implemented — [`SpkOps::inverse_stellar_aberration`](src/spk.rs#L678) |

## CK — Spacecraft and instrument orientation

| C function | Status |
| --- | --- |
| [`ckcls_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckcls_c.html) | Unimplemented |
| [`ckcov_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckcov_c.html) | Unimplemented |
| [`ckfrot_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckfrot_c.html) | Unimplemented |
| [`ckfxfm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckfxfm_c.html) | Unimplemented |
| [`ckgp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckgp_c.html) | Unimplemented |
| [`ckgpav_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckgpav_c.html) | Unimplemented |
| [`ckgr02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckgr02_c.html) | Unimplemented |
| [`ckgr03_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckgr03_c.html) | Unimplemented |
| [`cklpf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cklpf_c.html) | Unimplemented |
| [`ckmeta_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckmeta_c.html) | Unimplemented |
| [`cknr02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cknr02_c.html) | Unimplemented |
| [`cknr03_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cknr03_c.html) | Unimplemented |
| [`ckobj_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckobj_c.html) | Unimplemented |
| [`ckopn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckopn_c.html) | Unimplemented |
| [`ckupf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckupf_c.html) | Unimplemented |
| [`ckw01_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckw01_c.html) | Unimplemented |
| [`ckw02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckw02_c.html) | Unimplemented |
| [`ckw03_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckw03_c.html) | Unimplemented |
| [`ckw05_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckw05_c.html) | Unimplemented |

## PCK — Planetary orientation

| C function | Status |
| --- | --- |
| [`pckcls_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pckcls_c.html) | Unimplemented |
| [`pckcov_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pckcov_c.html) | Unimplemented |
| [`pckfrm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pckfrm_c.html) | Unimplemented |
| [`pcklof_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pcklof_c.html) | Unimplemented |
| [`pckopn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pckopn_c.html) | Unimplemented |
| [`pckuof_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pckuof_c.html) | Unimplemented |
| [`pckw02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pckw02_c.html) | Unimplemented |
| [`tipbod_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tipbod_c.html) | Unimplemented |
| [`tisbod_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tisbod_c.html) | Unimplemented |

## DSK — Digital shape kernels and plate models

| C function | Status |
| --- | --- |
| [`dskb02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskb02_c.html) | Unimplemented |
| [`dskcls_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskcls_c.html) | Unimplemented |
| [`dskd02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskd02_c.html) | Unimplemented |
| [`dskgd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskgd_c.html) | Unimplemented |
| [`dskgtl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskgtl_c.html) | Unimplemented |
| [`dski02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dski02_c.html) | Unimplemented |
| [`dskmi2_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskmi2_c.html) | Unimplemented |
| [`dskn02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskn02_c.html) | Unimplemented |
| [`dskobj_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskobj_c.html) | Unimplemented |
| [`dskopn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskopn_c.html) | Unimplemented |
| [`dskp02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskp02_c.html) | Unimplemented |
| [`dskrb2_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskrb2_c.html) | Unimplemented |
| [`dsksrf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dsksrf_c.html) | Unimplemented |
| [`dskstl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskstl_c.html) | Unimplemented |
| [`dskv02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskv02_c.html) | Unimplemented |
| [`dskw02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskw02_c.html) | Unimplemented |
| [`dskx02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskx02_c.html) | Unimplemented |
| [`dskxsi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskxsi_c.html) | Unimplemented |
| [`dskxv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskxv_c.html) | Unimplemented |
| [`dskz02_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dskz02_c.html) | Unimplemented |
| [`illum_pl02`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/illum_pl02.html) | Unimplemented |
| [`illum_plid_pl02`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/illum_plid_pl02.html) | Unimplemented |
| [`limb_pl02`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/limb_pl02.html) | Unimplemented |
| [`llgrid_pl02`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/llgrid_pl02.html) | Unimplemented |
| [`pltar_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pltar_c.html) | Unimplemented |
| [`pltexp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pltexp_c.html) | Unimplemented |
| [`pltnp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pltnp_c.html) | Unimplemented |
| [`pltnrm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pltnrm_c.html) | Unimplemented |
| [`pltvol_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pltvol_c.html) | Unimplemented |
| [`subpt_pl02`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/subpt_pl02.html) | Unimplemented |
| [`subsol_pl02`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/subsol_pl02.html) | Unimplemented |
| [`term_pl02`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/term_pl02.html) | Unimplemented |

## EK — Event kernels

| C function | Status |
| --- | --- |
| [`ekacec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekacec_c.html) | Unimplemented |
| [`ekaced_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekaced_c.html) | Unimplemented |
| [`ekacei_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekacei_c.html) | Unimplemented |
| [`ekaclc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekaclc_c.html) | Unimplemented |
| [`ekacld_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekacld_c.html) | Unimplemented |
| [`ekacli_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekacli_c.html) | Unimplemented |
| [`ekappr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekappr_c.html) | Unimplemented |
| [`ekbseg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekbseg_c.html) | Unimplemented |
| [`ekccnt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekccnt_c.html) | Unimplemented |
| [`ekcii_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekcii_c.html) | Unimplemented |
| [`ekcls_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekcls_c.html) | Unimplemented |
| [`ekdelr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekdelr_c.html) | Unimplemented |
| [`ekffld_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekffld_c.html) | Unimplemented |
| [`ekfind_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekfind_c.html) | Unimplemented |
| [`ekgc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekgc_c.html) | Unimplemented |
| [`ekgd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekgd_c.html) | Unimplemented |
| [`ekgi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekgi_c.html) | Unimplemented |
| [`ekifld_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekifld_c.html) | Unimplemented |
| [`ekinsr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekinsr_c.html) | Unimplemented |
| [`eklef_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/eklef_c.html) | Unimplemented |
| [`eknelt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/eknelt_c.html) | Unimplemented |
| [`eknseg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/eknseg_c.html) | Unimplemented |
| [`ekntab_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekntab_c.html) | Unimplemented |
| [`ekopn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekopn_c.html) | Unimplemented |
| [`ekopr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekopr_c.html) | Unimplemented |
| [`ekops_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekops_c.html) | Unimplemented |
| [`ekopw_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekopw_c.html) | Unimplemented |
| [`ekpsel_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekpsel_c.html) | Unimplemented |
| [`ekrcec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekrcec_c.html) | Unimplemented |
| [`ekrced_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekrced_c.html) | Unimplemented |
| [`ekrcei_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekrcei_c.html) | Unimplemented |
| [`ekssum_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekssum_c.html) | Unimplemented |
| [`ektnam_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ektnam_c.html) | Unimplemented |
| [`ekucec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekucec_c.html) | Unimplemented |
| [`ekuced_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekuced_c.html) | Unimplemented |
| [`ekucei_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekucei_c.html) | Unimplemented |
| [`ekuef_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ekuef_c.html) | Unimplemented |

## SCLK — Spacecraft clocks

| C function | Status |
| --- | --- |
| [`scdecd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/scdecd_c.html) | Unimplemented |
| [`sce2c_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sce2c_c.html) | Unimplemented |
| [`sce2s_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sce2s_c.html) | Unimplemented |
| [`sce2t_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sce2t_c.html) | Unimplemented |
| [`scencd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/scencd_c.html) | Unimplemented |
| [`scfmt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/scfmt_c.html) | Unimplemented |
| [`scpart_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/scpart_c.html) | Unimplemented |
| [`scs2e_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/scs2e_c.html) | Unimplemented |
| [`sct2e_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sct2e_c.html) | Unimplemented |
| [`sctiks_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sctiks_c.html) | Unimplemented |

## Kernel management

| C function | Status |
| --- | --- |
| [`furnsh_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/furnsh_c.html) | Implemented — [`KernelOps::furnish`](src/kernel.rs#L17) |
| [`kclear_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kclear_c.html) | Implemented — [`KernelOps::clear`](src/kernel.rs#L37) |
| [`kdata_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kdata_c.html) | Implemented — [`KernelOps::loaded`](src/kernel.rs#L56) |
| [`kinfo_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kinfo_c.html) | Implemented — [`KernelOps::info`](src/kernel.rs#L94) |
| [`ktotal_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ktotal_c.html) | Implemented — [`KernelOps::total`](src/kernel.rs#L46) |
| [`unload_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/unload_c.html) | Implemented — [`KernelOps::unload`](src/kernel.rs#L27) |

## Kernel pool

| C function | Status |
| --- | --- |
| [`badkpv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/badkpv_c.html) | Unimplemented |
| [`clpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/clpool_c.html) | Unimplemented |
| [`cvpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cvpool_c.html) | Unimplemented |
| [`dtpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dtpool_c.html) | Unimplemented |
| [`dvpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dvpool_c.html) | Unimplemented |
| [`expool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/expool_c.html) | Unimplemented |
| [`gcpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gcpool_c.html) | Unimplemented |
| [`gdpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gdpool_c.html) | Unimplemented |
| [`gipool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gipool_c.html) | Unimplemented |
| [`gnpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gnpool_c.html) | Unimplemented |
| [`ldpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ldpool_c.html) | Unimplemented |
| [`lmpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lmpool_c.html) | Unimplemented |
| [`pcpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pcpool_c.html) | Unimplemented |
| [`pdpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pdpool_c.html) | Unimplemented |
| [`pipool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pipool_c.html) | Unimplemented |
| [`stpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/stpool_c.html) | Unimplemented |
| [`swpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/swpool_c.html) | Unimplemented |
| [`szpool_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/szpool_c.html) | Unimplemented |

## Time and calendars

| C function | Status |
| --- | --- |
| [`b1900_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/b1900_c.html) | Implemented — [`time::B1900`](src/constants.rs#L14) |
| [`b1950_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/b1950_c.html) | Implemented — [`time::B1950`](src/constants.rs#L19) |
| [`deltet_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/deltet_c.html) | Implemented — [`TimeOps::delta_et`](src/time/mod.rs#L50) |
| [`et2lst_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/et2lst_c.html) | Implemented — [`TimeOps::et_to_local_solar_time`](src/time/local_solar_time.rs#L41) |
| [`et2utc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/et2utc_c.html) | Implemented — [`TimeOps::et_to_utc`](src/time/time_strings.rs#L166) |
| [`etcal_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/etcal_c.html) | Unplanned — produces unlabelled TDB calendar strings that can be misinterpreted as UTC |
| [`j1900_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/j1900_c.html) | Implemented — [`time::J1900`](src/constants.rs#L24) |
| [`j1950_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/j1950_c.html) | Implemented — [`time::J1950`](src/constants.rs#L29) |
| [`j2000_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/j2000_c.html) | Implemented — [`time::J2000`](src/constants.rs#L34) |
| [`j2100_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/j2100_c.html) | Implemented — [`time::J2100`](src/constants.rs#L39) |
| [`jyear_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/jyear_c.html) | Implemented — [`time::SECONDS_PER_JULIAN_YEAR`](src/constants.rs#L49) |
| [`str2et_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/str2et_c.html) | Implemented — [`TimeOps::string_to_et`](src/time/time_strings.rs#L69) |
| [`timdef_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timdef_c.html) | Implemented — [`TimeOps::get_default_calendar`](src/time/defaults.rs#L42), [`TimeOps::set_default_calendar`](src/time/defaults.rs#L63), [`TimeOps::get_default_time_system`](src/time/defaults.rs#L73), [`TimeOps::set_default_time_system`](src/time/defaults.rs#L94), [`TimeOps::get_default_time_zone`](src/time/defaults.rs#L104), [`TimeOps::set_default_time_zone`](src/time/defaults.rs#L117) |
| [`timout_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timout_c.html) | Implemented — [`TimeOps::et_to_string`](src/time/time_strings.rs#L115) |
| [`tparch_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tparch_c.html) | Implemented — [`TimeOps::set_time_component_checks`](src/time/defaults.rs#L128) |
| [`tparse_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tparse_c.html) | Implemented — [`TimeOps::parse_utc_seconds`](src/time/time_strings.rs#L87) |
| [`tpictr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tpictr_c.html) | Implemented — [`TimeOps::infer_time_picture`](src/time/time_strings.rs#L134) |
| [`tsetyr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tsetyr_c.html) | Implemented — [`TimeOps::set_year_expansion_start`](src/time/defaults.rs#L142) |
| [`tyear_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tyear_c.html) | Implemented — [`time::SECONDS_PER_TROPICAL_YEAR`](src/constants.rs#L54) |
| [`unitim_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/unitim_c.html) | Implemented — [`TimeOps::convert_uniform_time`](src/time/uniform.rs#L52) |
| [`utc2et_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/utc2et_c.html) | Unplanned — NAIF recommends `str2et_c` via [`TimeOps::string_to_et`](src/time/time_strings.rs#L69) |

## Reference frames

| C function | Status |
| --- | --- |
| [`bltfrm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bltfrm_c.html) | Implemented — [`FrameOps::built_in`](src/frame.rs#L219) |
| [`ccifrm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ccifrm_c.html) | Implemented — [`FrameOps::by_class`](src/frame.rs#L139) |
| [`cidfrm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cidfrm_c.html) | Implemented — [`FrameOps::for_body_id`](src/frame.rs#L172) |
| [`cnmfrm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cnmfrm_c.html) | Implemented — [`FrameOps::for_body_name`](src/frame.rs#L194) |
| [`frame_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/frame_c.html) | Implemented — [`FrameOps::basis`](src/frame.rs#L326) |
| [`frinfo_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/frinfo_c.html) | Implemented — [`FrameOps::info`](src/frame.rs#L125) |
| [`frmnam_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/frmnam_c.html) | Implemented — [`FrameOps::name`](src/frame.rs#L115) |
| [`kplfrm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kplfrm_c.html) | Implemented — [`FrameOps::kernel_pool`](src/frame.rs#L233) |
| [`namfrm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/namfrm_c.html) | Implemented — [`FrameOps::id`](src/frame.rs#L105) |
| [`pxform_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pxform_c.html) | Implemented — [`FrameOps::position_transform`](src/frame.rs#L246) |
| [`pxfrm2_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pxfrm2_c.html) | Implemented — [`FrameOps::position_transform_at_epochs`](src/frame.rs#L268) |
| [`sxform_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sxform_c.html) | Implemented — [`FrameOps::state_transform`](src/frame.rs#L292) |
| [`tkfram_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tkfram_c.html) | Implemented — [`FrameOps::fixed_offset`](src/frame.rs#L314) |
| [`twovec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/twovec_c.html) | Implemented — [`FrameOps::from_vectors`](src/frame.rs#L337) |
| [`twovxf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/twovxf_c.html) | Implemented — [`FrameOps::from_states`](src/frame.rs#L362) |

## Coordinate conversions and Jacobians

| C function | Status |
| --- | --- |
| [`azlrec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/azlrec_c.html) | Implemented — [`CoordinateOps::azel_to_rect`](src/coordinates/position.rs#L39) |
| [`cyllat_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cyllat_c.html) | Implemented — [`CoordinateOps::cylindrical_to_latitudinal`](src/coordinates/position.rs#L202) |
| [`cylrec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cylrec_c.html) | Implemented — [`CoordinateOps::cylindrical_to_rect`](src/coordinates/position.rs#L147) |
| [`cylsph_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cylsph_c.html) | Implemented — [`CoordinateOps::cylindrical_to_spherical`](src/coordinates/position.rs#L234) |
| [`dazldr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dazldr_c.html) | Implemented — [`CoordinateOps::rect_to_azel_jacobian`](src/coordinates/jacobian.rs#L23) |
| [`dcyldr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dcyldr_c.html) | Implemented — [`CoordinateOps::rect_to_cylindrical_jacobian`](src/coordinates/jacobian.rs#L111) |
| [`dgeodr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dgeodr_c.html) | Implemented — [`CoordinateOps::rect_to_geodetic_jacobian`](src/coordinates/jacobian.rs#L126) |
| [`dlatdr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlatdr_c.html) | Implemented — [`CoordinateOps::rect_to_latitudinal_jacobian`](src/coordinates/jacobian.rs#L67) |
| [`dpgrdr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dpgrdr_c.html) | Implemented — [`CoordinateOps::rect_to_planetographic_jacobian`](src/coordinates/jacobian.rs#L168) |
| [`drdazl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdazl_c.html) | Implemented — [`CoordinateOps::azel_to_rect_jacobian`](src/coordinates/jacobian.rs#L45) |
| [`drdcyl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdcyl_c.html) | Implemented — [`CoordinateOps::cylindrical_to_rect_jacobian`](src/coordinates/jacobian.rs#L119) |
| [`drdgeo_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdgeo_c.html) | Implemented — [`CoordinateOps::geodetic_to_rect_jacobian`](src/coordinates/jacobian.rs#L147) |
| [`drdlat_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdlat_c.html) | Implemented — [`CoordinateOps::latitudinal_to_rect_jacobian`](src/coordinates/jacobian.rs#L75) |
| [`drdpgr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdpgr_c.html) | Implemented — [`CoordinateOps::planetographic_to_rect_jacobian`](src/coordinates/jacobian.rs#L191) |
| [`drdsph_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdsph_c.html) | Implemented — [`CoordinateOps::spherical_to_rect_jacobian`](src/coordinates/jacobian.rs#L97) |
| [`dsphdr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dsphdr_c.html) | Implemented — [`CoordinateOps::rect_to_spherical_jacobian`](src/coordinates/jacobian.rs#L89) |
| [`georec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/georec_c.html) | Implemented — [`CoordinateOps::geodetic_to_rect`](src/coordinates/position.rs#L276) |
| [`latcyl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/latcyl_c.html) | Implemented — [`CoordinateOps::latitudinal_to_cylindrical`](src/coordinates/position.rs#L186) |
| [`latrec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/latrec_c.html) | Implemented — [`CoordinateOps::latitudinal_to_rect`](src/coordinates/position.rs#L103) |
| [`latsph_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/latsph_c.html) | Implemented — [`CoordinateOps::latitudinal_to_spherical`](src/coordinates/position.rs#L154) |
| [`pgrrec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pgrrec_c.html) | Implemented — [`CoordinateOps::planetographic_to_rect`](src/coordinates/position.rs#L327) |
| [`radrec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/radrec_c.html) | Implemented — [`CoordinateOps::radec_to_rect`](src/coordinates/position.rs#L78) |
| [`recazl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recazl_c.html) | Implemented — [`CoordinateOps::rect_to_azel`](src/coordinates/position.rs#L17) |
| [`reccyl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/reccyl_c.html) | Implemented — [`CoordinateOps::rect_to_cylindrical`](src/coordinates/position.rs#L132) |
| [`recgeo_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recgeo_c.html) | Implemented — [`CoordinateOps::rect_to_geodetic`](src/coordinates/position.rs#L252) |
| [`reclat_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/reclat_c.html) | Implemented — [`CoordinateOps::rect_to_latitudinal`](src/coordinates/position.rs#L85) |
| [`recpgr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recpgr_c.html) | Implemented — [`CoordinateOps::rect_to_planetographic`](src/coordinates/position.rs#L300) |
| [`recrad_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recrad_c.html) | Implemented — [`CoordinateOps::rect_to_radec`](src/coordinates/position.rs#L60) |
| [`recsph_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recsph_c.html) | Implemented — [`CoordinateOps::rect_to_spherical`](src/coordinates/position.rs#L110) |
| [`sphcyl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sphcyl_c.html) | Implemented — [`CoordinateOps::spherical_to_cylindrical`](src/coordinates/position.rs#L218) |
| [`sphlat_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sphlat_c.html) | Implemented — [`CoordinateOps::spherical_to_latitudinal`](src/coordinates/position.rs#L170) |
| [`sphrec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sphrec_c.html) | Implemented — [`CoordinateOps::spherical_to_rect`](src/coordinates/position.rs#L125) |
| [`srfrec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfrec_c.html) | Implemented — [`CoordinateOps::surface_to_rect`](src/coordinates/position.rs#L353) |
| [`xfmsta_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/xfmsta_c.html) | Implemented — [`CoordinateOps::transform_state`](src/coordinates/state.rs#L186), [`CoordinateOps::transform_state_with_body`](src/coordinates/state.rs#L200) |

## Observation geometry

| C function | Status |
| --- | --- |
| [`edterm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/edterm_c.html) | Implemented — [`ObservationOps::ellipsoid_terminator`](src/observation/curves.rs#L148) |
| [`illum_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/illum_c.html) | Unplanned — deprecated in favour of `ilumin_c` |
| [`illumf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/illumf_c.html) | Implemented — [`ObservationOps::illumination_angles_with_flags`](src/observation/illumination.rs#L92) |
| [`illumg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/illumg_c.html) | Implemented — [`ObservationOps::illumination_angles`](src/observation/illumination.rs#L43) |
| [`ilumin_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ilumin_c.html) | Unplanned — equivalent to `illumg_c` with `"SUN"` as the illumination source |
| [`latsrf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/latsrf_c.html) | Implemented — [`ObservationOps::surface_points`](src/observation/surface.rs#L287) |
| [`limbpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/limbpt_c.html) | Implemented (unsafe) — [`ObservationOps::limb_points`](src/observation/curves.rs#L257) — N0067 can write past the output buffers if the total across all cuts exceeds `max_points`. |
| [`lspcn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lspcn_c.html) | Implemented — [`ObservationOps::solar_longitude`](src/observation/mod.rs#L123) |
| [`occult_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/occult_c.html) | Implemented — [`ObservationOps::occultation`](src/observation/mod.rs#L203) |
| [`phaseq_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/phaseq_c.html) | Implemented — [`ObservationOps::phase_angle`](src/observation/mod.rs#L143) |
| [`sincpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sincpt_c.html) | Implemented — [`ObservationOps::surface_intercept`](src/observation/surface.rs#L198) |
| [`srfnrm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfnrm_c.html) | Implemented — [`ObservationOps::surface_normals`](src/observation/surface.rs#L318) |
| [`srfxpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfxpt_c.html) | Unplanned — deprecated in favour of `sincpt_c` |
| [`subpnt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/subpnt_c.html) | Implemented — [`ObservationOps::sub_observer_point`](src/observation/surface.rs#L133) |
| [`subpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/subpt_c.html) | Unplanned — deprecated in favour of `subpnt_c` |
| [`subslr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/subslr_c.html) | Implemented — [`ObservationOps::sub_solar_point`](src/observation/surface.rs#L165) |
| [`subsol_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/subsol_c.html) | Unplanned — deprecated in favour of `subslr_c` |
| [`tangpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tangpt_c.html) | Implemented — [`ObservationOps::tangent_point`](src/observation/surface.rs#L238) |
| [`termpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/termpt_c.html) | Implemented — [`ObservationOps::terminator_points`](src/observation/curves.rs#L194) |
| [`trgsep_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/trgsep_c.html) | Implemented — [`ObservationOps::target_separation`](src/observation/mod.rs#L169) |

## GF — Geometry Finder

| C function | Status |
| --- | --- |
| [`gfbail_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfbail_c.html) | Unplanned — use [`SearchInterrupt::is_interrupted`](src/gf/callbacks.rs#L35) |
| [`gfclrh_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfclrh_c.html) | Unplanned — use [`SearchInterrupt::clear`](src/gf/callbacks.rs#L40) |
| [`gfdist_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfdist_c.html) | Implemented — [`GfOps::distance_search`](src/gf/scalar.rs#L48) |
| [`gfevnt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfevnt_c.html) | Implemented — [`GfOps::event_search`](src/gf/event.rs#L217) |
| [`gffove_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gffove_c.html) | Implemented — [`GfOps::ray_in_fov_event_search`](src/gf/boolean.rs#L244), [`GfOps::target_in_fov_event_search`](src/gf/boolean.rs#L275) |
| [`gfilum_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfilum_c.html) | Implemented — [`GfOps::illumination_angle_search`](src/gf/scalar.rs#L171) |
| [`gfinth_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfinth_c.html) | Unplanned — use [`SearchInterrupt::interrupt`](src/gf/callbacks.rs#L30) |
| [`gfocce_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfocce_c.html) | Implemented — [`GfOps::occultation_event_search`](src/gf/boolean.rs#L194) |
| [`gfoclt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfoclt_c.html) | Implemented — [`GfOps::occultation_search`](src/gf/boolean.rs#L84) |
| [`gfpa_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfpa_c.html) | Implemented — [`GfOps::phase_angle_search`](src/gf/scalar.rs#L128) |
| [`gfposc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfposc_c.html) | Implemented — [`GfOps::position_coordinate_search`](src/gf/scalar.rs#L267) |
| [`gfrefn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfrefn_c.html) | Implemented (internal) — [`gf::callbacks::refine`](src/gf/callbacks.rs#L300) |
| [`gfrepf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfrepf_c.html) | Unplanned — use [`SearchProgress`](src/gf/callbacks.rs#L57) callbacks |
| [`gfrepi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfrepi_c.html) | Unplanned — use [`SearchProgress`](src/gf/callbacks.rs#L57) callbacks |
| [`gfrepu_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfrepu_c.html) | Unplanned — use [`SearchProgress`](src/gf/callbacks.rs#L57) callbacks |
| [`gfrfov_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfrfov_c.html) | Implemented — [`GfOps::ray_in_fov_search`](src/gf/boolean.rs#L126) |
| [`gfrr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfrr_c.html) | Implemented — [`GfOps::range_rate_search`](src/gf/scalar.rs#L88) |
| [`gfsep_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfsep_c.html) | Implemented — [`GfOps::separation_search`](src/gf/scalar.rs#L217) |
| [`gfsntc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfsntc_c.html) | Implemented — [`GfOps::surface_intercept_coordinate_search`](src/gf/scalar.rs#L360) |
| [`gfsstp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfsstp_c.html) | Implemented (internal) — [`GfOps::run_search`](src/gf/callbacks.rs#L382) |
| [`gfstep_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfstep_c.html) | Implemented (internal) — [`gf::callbacks::step`](src/gf/callbacks.rs#L280) |
| [`gfstol_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfstol_c.html) | Implemented — [`GfOps::set_convergence_tolerance`](src/gf/mod.rs#L102) |
| [`gfsubc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfsubc_c.html) | Implemented — [`GfOps::sub_observer_coordinate_search`](src/gf/scalar.rs#L312) |
| [`gftfov_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gftfov_c.html) | Implemented — [`GfOps::target_in_fov_search`](src/gf/boolean.rs#L161) |
| [`gfudb_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfudb_c.html) | Implemented — [`GfOps::user_defined_boolean_search`](src/gf/user_defined.rs#L68) |
| [`gfuds_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfuds_c.html) | Implemented — [`GfOps::user_defined_scalar_search`](src/gf/user_defined.rs#L101) |
| [`uddc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/uddc_c.html) | Implemented (internal) — [`gf::callbacks::predicate`](src/gf/callbacks.rs#L234) via `Decreasing::Numerical` |
| [`uddf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/uddf_c.html) | Implemented — [`GfOps::derivative`](src/gf/user_defined.rs#L37) |
| [`udf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/udf_c.html) | Implemented (internal) — [`GfOps::user_defined_boolean_search`](src/gf/user_defined.rs#L68) |

## Body and surface identifiers and constants

| C function | Status |
| --- | --- |
| [`bodc2n_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodc2n_c.html) | Implemented — [`BodyOps::name`](src/body.rs#L51) |
| [`bodc2s_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodc2s_c.html) | Implemented — [`BodyOps::name_or_id`](src/body.rs#L62) |
| [`boddef_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/boddef_c.html) | Implemented — [`BodyOps::define`](src/body.rs#L74) |
| [`bodfnd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodfnd_c.html) | Implemented — [`BodyOps::has_constant`](src/body.rs#L83) |
| [`bodn2c_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodn2c_c.html) | Implemented — [`BodyOps::id`](src/body.rs#L23) |
| [`bods2c_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bods2c_c.html) | Implemented — [`BodyOps::resolve_id`](src/body.rs#L34) |
| [`bodvar_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodvar_c.html) | Unplanned — deprecated in favour of `bodvcd_c` and `bodvrd_c` |
| [`bodvcd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodvcd_c.html) | Implemented — [`BodyOps::constants`](src/body.rs#L94) |
| [`bodvrd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodvrd_c.html) | Implemented — [`BodyOps::constants_by_name`](src/body.rs#L119) |
| [`srfc2s_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfc2s_c.html) | Implemented — [`BodyOps::surface_name`](src/body.rs#L187) |
| [`srfcss_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfcss_c.html) | Implemented — [`BodyOps::surface_name_by_body_name`](src/body.rs#L210) |
| [`srfs2c_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfs2c_c.html) | Implemented — [`BodyOps::surface_id_by_body_name`](src/body.rs#L165) |
| [`srfscc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfscc_c.html) | Implemented — [`BodyOps::surface_id`](src/body.rs#L143) |

## Instrument fields of view

| C function | Status |
| --- | --- |
| [`fovray_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/fovray_c.html) | Unimplemented |
| [`fovtrg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/fovtrg_c.html) | Unimplemented |
| [`getfov_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/getfov_c.html) | Unimplemented |
| [`getfvn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/getfvn_c.html) | Unimplemented |

## Conics and orbit propagation

| C function | Status |
| --- | --- |
| [`conics_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/conics_c.html) | Unimplemented |
| [`eqncpv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/eqncpv_c.html) | Unimplemented |
| [`evsgp4_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/evsgp4_c.html) | Unimplemented |
| [`getelm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/getelm_c.html) | Unimplemented |
| [`oscelt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/oscelt_c.html) | Unimplemented |
| [`oscltx_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/oscltx_c.html) | Unimplemented |
| [`prop2b_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/prop2b_c.html) | Unimplemented |

## Ellipses and ellipsoids

| C function | Status |
| --- | --- |
| [`cgv2el_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cgv2el_c.html) | Unimplemented |
| [`dnearp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dnearp_c.html) | Unimplemented |
| [`edlimb_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/edlimb_c.html) | Unimplemented |
| [`ednmpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ednmpt_c.html) | Unimplemented |
| [`edpnt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/edpnt_c.html) | Unimplemented |
| [`el2cgv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/el2cgv_c.html) | Unimplemented |
| [`nearpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/nearpt_c.html) | Unimplemented |
| [`npedln_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/npedln_c.html) | Unimplemented |
| [`npelpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/npelpt_c.html) | Unimplemented |
| [`saelgv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/saelgv_c.html) | Unimplemented |
| [`surfnm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/surfnm_c.html) | Unimplemented |
| [`surfpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/surfpt_c.html) | Unimplemented |
| [`surfpv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/surfpv_c.html) | Unimplemented |

## Planes and intersections

| C function | Status |
| --- | --- |
| [`inedpl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/inedpl_c.html) | Unimplemented |
| [`inelpl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/inelpl_c.html) | Unimplemented |
| [`inrypl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/inrypl_c.html) | Unimplemented |
| [`nvc2pl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/nvc2pl_c.html) | Unimplemented |
| [`nvp2pl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/nvp2pl_c.html) | Unimplemented |
| [`pjelpl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pjelpl_c.html) | Unimplemented |
| [`pl2nvc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pl2nvc_c.html) | Unimplemented |
| [`pl2nvp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pl2nvp_c.html) | Unimplemented |
| [`pl2psv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pl2psv_c.html) | Unimplemented |
| [`psv2pl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/psv2pl_c.html) | Unimplemented |
| [`vprjp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vprjp_c.html) | Unimplemented |
| [`vprjpi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vprjpi_c.html) | Unimplemented |

## Sets

The crate implements only integer sets because CSPICE uses them for object, frame and surface IDs. The crate does not wrap routines that require character or double-precision sets.

Use `Set::as_slice()` to read the sorted, unique IDs and Rust collections to combine or filter them.

| C function | Status |
| --- | --- |
| [`diff_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/diff_c.html) | Unplanned — use Rust collections for set operations |
| [`elemc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/elemc_c.html) | Unplanned — character sets not required |
| [`elemd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/elemd_c.html) | Unplanned — double-precision sets not required |
| [`elemi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/elemi_c.html) | Implemented — [`Set::contains`](src/set.rs#L35) |
| [`insrtc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/insrtc_c.html) | Unplanned — character sets not required |
| [`insrtd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/insrtd_c.html) | Unplanned — double-precision sets not required |
| [`insrti_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/insrti_c.html) | Unplanned — CSPICE populates integer sets as output buffers |
| [`inter_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/inter_c.html) | Unplanned — use Rust collections for set operations |
| [`ordc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ordc_c.html) | Unplanned — character sets not required |
| [`ordd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ordd_c.html) | Unplanned — double-precision sets not required |
| [`ordi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ordi_c.html) | Unplanned — use binary search on `Set::as_slice()` |
| [`removc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/removc_c.html) | Unplanned — character sets not required |
| [`removd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/removd_c.html) | Unplanned — double-precision sets not required |
| [`removi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/removi_c.html) | Unplanned — CSPICE populates integer sets as output buffers |
| [`sdiff_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sdiff_c.html) | Unplanned — use Rust collections for set operations |
| [`set_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/set_c.html) | Unplanned — use Rust collections for set operations |
| [`union_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/union_c.html) | Unplanned — use Rust collections for set operations |
| [`valid_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/valid_c.html) | Unplanned — only CSPICE creates populated sets |

## Vectors and state vectors

| C function | Status |
| --- | --- |
| [`ducrss_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ducrss_c.html) | Unimplemented |
| [`dvcrss_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dvcrss_c.html) | Unimplemented |
| [`dvdot_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dvdot_c.html) | Unimplemented |
| [`dvhat_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dvhat_c.html) | Unimplemented |
| [`dvnorm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dvnorm_c.html) | Unimplemented |
| [`dvsep_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dvsep_c.html) | Unimplemented |
| [`nplnpt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/nplnpt_c.html) | Unimplemented |
| [`ucrss_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ucrss_c.html) | Unimplemented |
| [`unorm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/unorm_c.html) | Unimplemented |
| [`unormg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/unormg_c.html) | Unimplemented |
| [`vadd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vadd_c.html) | Unimplemented |
| [`vaddg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vaddg_c.html) | Unimplemented |
| [`vcrss_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vcrss_c.html) | Unimplemented |
| [`vdist_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vdist_c.html) | Unimplemented |
| [`vdistg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vdistg_c.html) | Unimplemented |
| [`vdot_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vdot_c.html) | Unimplemented |
| [`vdotg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vdotg_c.html) | Unimplemented |
| [`vequ_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vequ_c.html) | Unimplemented |
| [`vequg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vequg_c.html) | Unimplemented |
| [`vhat_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vhat_c.html) | Unimplemented |
| [`vhatg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vhatg_c.html) | Unimplemented |
| [`vlcom3_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vlcom3_c.html) | Unimplemented |
| [`vlcom_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vlcom_c.html) | Unimplemented |
| [`vlcomg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vlcomg_c.html) | Unimplemented |
| [`vminug_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vminug_c.html) | Unimplemented |
| [`vminus_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vminus_c.html) | Unimplemented |
| [`vnorm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vnorm_c.html) | Unimplemented |
| [`vnormg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vnormg_c.html) | Unimplemented |
| [`vpack_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vpack_c.html) | Unimplemented |
| [`vperp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vperp_c.html) | Unimplemented |
| [`vproj_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vproj_c.html) | Unimplemented |
| [`vprojg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vprojg_c.html) | Unimplemented |
| [`vrel_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vrel_c.html) | Unimplemented |
| [`vrelg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vrelg_c.html) | Unimplemented |
| [`vrotv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vrotv_c.html) | Unimplemented |
| [`vscl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vscl_c.html) | Unimplemented |
| [`vsclg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vsclg_c.html) | Unimplemented |
| [`vsep_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vsep_c.html) | Implemented — [`VectorOps::separation_angle`](src/vector.rs#L26) |
| [`vsepg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vsepg_c.html) | Unimplemented |
| [`vsub_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vsub_c.html) | Unimplemented |
| [`vsubg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vsubg_c.html) | Unimplemented |
| [`vtmv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vtmv_c.html) | Unimplemented |
| [`vtmvg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vtmvg_c.html) | Unimplemented |
| [`vupack_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vupack_c.html) | Unimplemented |
| [`vzero_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vzero_c.html) | Unimplemented |
| [`vzerog_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vzerog_c.html) | Unimplemented |

## Matrices

| C function | Status |
| --- | --- |
| [`det_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/det_c.html) | Unimplemented |
| [`diags2_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/diags2_c.html) | Unimplemented |
| [`ident_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ident_c.html) | Unimplemented |
| [`invert_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/invert_c.html) | Unimplemented |
| [`invort_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/invort_c.html) | Unimplemented |
| [`invstm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/invstm_c.html) | Unimplemented |
| [`mequ_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mequ_c.html) | Unimplemented |
| [`mequg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mequg_c.html) | Unimplemented |
| [`mtxm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mtxm_c.html) | Unimplemented |
| [`mtxmg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mtxmg_c.html) | Unimplemented |
| [`mtxv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mtxv_c.html) | Unimplemented |
| [`mtxvg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mtxvg_c.html) | Unimplemented |
| [`mxm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mxm_c.html) | Unimplemented |
| [`mxmg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mxmg_c.html) | Unimplemented |
| [`mxmt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mxmt_c.html) | Unimplemented |
| [`mxmtg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mxmtg_c.html) | Unimplemented |
| [`mxv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mxv_c.html) | Unimplemented |
| [`mxvg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mxvg_c.html) | Unimplemented |
| [`trace_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/trace_c.html) | Unimplemented |
| [`xpose6_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/xpose6_c.html) | Unimplemented |
| [`xpose_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/xpose_c.html) | Unimplemented |
| [`xposeg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/xposeg_c.html) | Unimplemented |

## Rotations and quaternions

| C function | Status |
| --- | --- |
| [`axisar_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/axisar_c.html) | Unimplemented |
| [`eul2m_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/eul2m_c.html) | Unimplemented |
| [`eul2xf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/eul2xf_c.html) | Unimplemented |
| [`isrot_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/isrot_c.html) | Unimplemented |
| [`m2eul_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/m2eul_c.html) | Unimplemented |
| [`m2q_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/m2q_c.html) | Unimplemented |
| [`q2m_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/q2m_c.html) | Unimplemented |
| [`qdq2av_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/qdq2av_c.html) | Unimplemented |
| [`qxq_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/qxq_c.html) | Unimplemented |
| [`rav2xf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/rav2xf_c.html) | Unimplemented |
| [`raxisa_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/raxisa_c.html) | Unimplemented |
| [`rotate_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/rotate_c.html) | Unimplemented |
| [`rotmat_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/rotmat_c.html) | Unimplemented |
| [`rotvec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/rotvec_c.html) | Unimplemented |
| [`xf2eul_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/xf2eul_c.html) | Unimplemented |
| [`xf2rav_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/xf2rav_c.html) | Unimplemented |

## Interpolation and numerical methods

| C function | Status |
| --- | --- |
| [`brcktd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/brcktd_c.html) | Unimplemented |
| [`brckti_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/brckti_c.html) | Unimplemented |
| [`chbder_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/chbder_c.html) | Unimplemented |
| [`chbigr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/chbigr_c.html) | Unimplemented |
| [`chbint_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/chbint_c.html) | Unimplemented |
| [`chbval_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/chbval_c.html) | Unimplemented |
| [`hrmesp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/hrmesp_c.html) | Unimplemented |
| [`hrmint_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/hrmint_c.html) | Unimplemented |
| [`lgresp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lgresp_c.html) | Unimplemented |
| [`lgrind_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lgrind_c.html) | Unimplemented |
| [`lgrint_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lgrint_c.html) | Unimplemented |
| [`maxd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/maxd_c.html) | Unimplemented |
| [`maxi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/maxi_c.html) | Unimplemented |
| [`mind_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mind_c.html) | Unimplemented |
| [`mini_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/mini_c.html) | Unimplemented |
| [`polyds_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/polyds_c.html) | Unimplemented |
| [`qderiv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/qderiv_c.html) | Unimplemented |
| [`rquad_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/rquad_c.html) | Unimplemented |
| [`sumad_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sumad_c.html) | Unimplemented |
| [`sumai_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sumai_c.html) | Unimplemented |

## Cells

The crate keeps CSPICE cells internal. `Set` uses an integer cell to store IDs, and `Window` uses a double-precision cell to store interval endpoints. Neither requires character cells.

| C function | Status |
| --- | --- |
| [`appndc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/appndc_c.html) | Unplanned — character cells not required |
| [`appndd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/appndd_c.html) | Unplanned — generic cells are internal |
| [`appndi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/appndi_c.html) | Unplanned — generic cells are internal |
| [`card_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/card_c.html) | Implemented — [`Set::cardinality`](src/set.rs#L25) |
| [`copy_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/copy_c.html) | Implemented — [`SetOps::copy`](src/set.rs#L64), [`WindowOps::copy`](src/window.rs#L135) |
| [`scard_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/scard_c.html) | Implemented — [`SetOps::clear`](src/set.rs#L54), [`WindowOps::clear`](src/window.rs#L125) |
| [`size_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/size_c.html) | Implemented — [`Set::capacity`](src/set.rs#L20), [`Window::capacity`](src/window.rs#L86) |
| [`ssize_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ssize_c.html) | Unplanned — constructors fix capacity at allocation |

## Windows

| C function | Status |
| --- | --- |
| [`wncard_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wncard_c.html) | Implemented — [`Window::cardinality`](src/window.rs#L91) |
| [`wncomd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wncomd_c.html) | Implemented — [`WindowOps::complement`](src/window.rs#L143) |
| [`wncond_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wncond_c.html) | Implemented — [`WindowOps::contract`](src/window.rs#L157) |
| [`wndifd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wndifd_c.html) | Implemented — [`WindowOps::difference`](src/window.rs#L170) |
| [`wnelmd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnelmd_c.html) | Implemented — [`WindowOps::contains_element`](src/window.rs#L189) |
| [`wnexpd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnexpd_c.html) | Implemented — [`WindowOps::expand`](src/window.rs#L202) |
| [`wnextd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnextd_c.html) | Implemented — [`WindowOps::extract`](src/window.rs#L215) |
| [`wnfetd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnfetd_c.html) | Implemented — [`Window::get`](src/window.rs#L106) |
| [`wnfild_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnfild_c.html) | Implemented — [`WindowOps::fill`](src/window.rs#L223) |
| [`wnfltd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnfltd_c.html) | Implemented — [`WindowOps::filter`](src/window.rs#L231) |
| [`wnincd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnincd_c.html) | Implemented — [`WindowOps::contains_interval`](src/window.rs#L245) |
| [`wninsd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wninsd_c.html) | Implemented — [`WindowOps::insert_interval`](src/window.rs#L259) |
| [`wnintd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnintd_c.html) | Implemented — [`WindowOps::intersect`](src/window.rs#L272) |
| [`wnreld_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnreld_c.html) | Implemented — [`WindowOps::compare`](src/window.rs#L291) |
| [`wnsumd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnsumd_c.html) | Implemented — [`WindowOps::summarize`](src/window.rs#L311) |
| [`wnunid_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnunid_c.html) | Implemented — [`WindowOps::union`](src/window.rs#L339) |
| [`wnvald_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnvald_c.html) | Implemented — [`WindowOps::from_intervals`](src/window.rs#L375) |

## Arrays, sorting and searching

| C function | Status |
| --- | --- |
| [`bschoc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bschoc_c.html) | Unimplemented |
| [`bschoi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bschoi_c.html) | Unimplemented |
| [`bsrchc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bsrchc_c.html) | Unimplemented |
| [`bsrchd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bsrchd_c.html) | Unimplemented |
| [`bsrchi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bsrchi_c.html) | Unimplemented |
| [`clearc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/clearc_c.html) | Unimplemented |
| [`cleard_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cleard_c.html) | Unimplemented |
| [`cleari_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cleari_c.html) | Unimplemented |
| [`esrchc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/esrchc_c.html) | Unimplemented |
| [`filld_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/filld_c.html) | Unimplemented |
| [`filli_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/filli_c.html) | Unimplemented |
| [`isordv_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/isordv_c.html) | Unimplemented |
| [`isrchc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/isrchc_c.html) | Unimplemented |
| [`isrchd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/isrchd_c.html) | Unimplemented |
| [`isrchi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/isrchi_c.html) | Unimplemented |
| [`lstlec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lstlec_c.html) | Unimplemented |
| [`lstled_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lstled_c.html) | Unimplemented |
| [`lstlei_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lstlei_c.html) | Unimplemented |
| [`lstltc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lstltc_c.html) | Unimplemented |
| [`lstltd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lstltd_c.html) | Unimplemented |
| [`lstlti_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lstlti_c.html) | Unimplemented |
| [`moved_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/moved_c.html) | Unimplemented |
| [`orderc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/orderc_c.html) | Unimplemented |
| [`orderd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/orderd_c.html) | Unimplemented |
| [`orderi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/orderi_c.html) | Unimplemented |
| [`reordc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/reordc_c.html) | Unimplemented |
| [`reordd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/reordd_c.html) | Unimplemented |
| [`reordi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/reordi_c.html) | Unimplemented |
| [`reordl_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/reordl_c.html) | Unimplemented |
| [`shellc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/shellc_c.html) | Unimplemented |
| [`shelld_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/shelld_c.html) | Unimplemented |
| [`shelli_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/shelli_c.html) | Unimplemented |

## Strings and parsing

| C function | Status |
| --- | --- |
| [`cmprss_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cmprss_c.html) | Unimplemented |
| [`cpos_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cpos_c.html) | Unimplemented |
| [`cposr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cposr_c.html) | Unimplemented |
| [`dp2hx_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dp2hx_c.html) | Unimplemented |
| [`eqstr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/eqstr_c.html) | Unimplemented |
| [`hx2dp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/hx2dp_c.html) | Unimplemented |
| [`iswhsp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/iswhsp_c.html) | Unimplemented |
| [`kxtrct_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kxtrct_c.html) | Unimplemented |
| [`lastnb_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lastnb_c.html) | Unimplemented |
| [`lcase_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lcase_c.html) | Unimplemented |
| [`lparse_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lparse_c.html) | Unimplemented |
| [`lparsm_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lparsm_c.html) | Unimplemented |
| [`lparss_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lparss_c.html) | Unplanned — character sets not required |
| [`lx4dec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lx4dec_c.html) | Unimplemented |
| [`lx4num_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lx4num_c.html) | Unimplemented |
| [`lx4sgn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lx4sgn_c.html) | Unimplemented |
| [`lx4uns_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lx4uns_c.html) | Unimplemented |
| [`lxqstr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lxqstr_c.html) | Unimplemented |
| [`matchi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/matchi_c.html) | Unimplemented |
| [`matchw_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/matchw_c.html) | Unimplemented |
| [`ncpos_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ncpos_c.html) | Unimplemented |
| [`ncposr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ncposr_c.html) | Unimplemented |
| [`nextwd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/nextwd_c.html) | Unimplemented |
| [`nthwd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/nthwd_c.html) | Unimplemented |
| [`pos_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pos_c.html) | Unimplemented |
| [`posr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/posr_c.html) | Unimplemented |
| [`prsdp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/prsdp_c.html) | Unimplemented |
| [`prsint_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/prsint_c.html) | Unimplemented |
| [`repmc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/repmc_c.html) | Unimplemented |
| [`repmct_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/repmct_c.html) | Unimplemented |
| [`repmd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/repmd_c.html) | Unimplemented |
| [`repmf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/repmf_c.html) | Unimplemented |
| [`repmi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/repmi_c.html) | Unimplemented |
| [`repml_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/repml_c.html) | Unimplemented |
| [`repmot_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/repmot_c.html) | Unimplemented |
| [`ucase_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ucase_c.html) | Unimplemented |

## Constants and units

| C function | Status |
| --- | --- |
| [`clight_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/clight_c.html) | Implemented — [`SPEED_OF_LIGHT`](src/constants.rs#L9) |
| [`convrt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/convrt_c.html) | Unimplemented |
| [`dpmax_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dpmax_c.html) | Unplanned — use `f64::MAX` |
| [`dpmin_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dpmin_c.html) | Unplanned — use `f64::MIN` |
| [`dpr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dpr_c.html) | Unplanned — use `f64::to_degrees` |
| [`halfpi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/halfpi_c.html) | Unplanned — use `std::f64::consts::FRAC_PI_2` |
| [`intmax_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/intmax_c.html) | Unplanned — use `SpiceInt::MAX` |
| [`intmin_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/intmin_c.html) | Unplanned — use `SpiceInt::MIN` |
| [`pi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pi_c.html) | Unplanned — use `std::f64::consts::PI` |
| [`rpd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/rpd_c.html) | Unplanned — use `f64::to_radians` |
| [`spd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spd_c.html) | Implemented — [`time::SECONDS_PER_DAY`](src/constants.rs#L44) |
| [`twopi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/twopi_c.html) | Unplanned — use `std::f64::consts::TAU` |

## Errors and diagnostics

| C function | Status |
| --- | --- |
| [`chkin_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/chkin_c.html) | Unplanned — use Rust error handling instead |
| [`chkout_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/chkout_c.html) | Unplanned — use Rust error handling instead  |
| [`erract_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/erract_c.html) | Implemented (internal) — [`error::configure_error_handling`](src/error.rs#L105) |
| [`errch_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/errch_c.html) | Unplanned — use Rust formatting instead|
| [`errdev_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/errdev_c.html) | Implemented (internal) — [`error::configure_error_handling`](src/error.rs#L105) |
| [`errdp_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/errdp_c.html) | Unplanned — use Rust formatting instead|
| [`errint_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/errint_c.html) | Unplanned — use Rust formatting instead|
| [`errprt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/errprt_c.html) | Unplanned — the wrapper suppresses CSPICE diagnostic output |
| [`failed_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/failed_c.html) | Implemented (internal) — [`error::get_last_error`](src/error.rs#L51) |
| [`getmsg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/getmsg_c.html) | Implemented (internal) — [`error::get_last_error`](src/error.rs#L51) |
| [`qcktrc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/qcktrc_c.html) | Unplanned — `trcdep_c` and `trcnam_c` provide individual traceback frames for `SpiceError::traceback` |
| [`reset_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/reset_c.html) | Implemented (internal) — [`error::get_last_error`](src/error.rs#L51) |
| [`return_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/return_c.html) | Unplanned — `failed_c` provides the same check in `RETURN` mode |
| [`setmsg_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/setmsg_c.html) | Unplanned — use Rust error types for custom messages |
| [`sigerr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sigerr_c.html) | Implemented (internal) — [`gf::callbacks::invoke`](src/gf/callbacks.rs#L198) |
| [`trcdep_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/trcdep_c.html) | Implemented (internal) — [`error::get_last_error`](src/error.rs#L51) |
| [`trcnam_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/trcnam_c.html) | Implemented (internal) — [`error::get_last_error`](src/error.rs#L51) |
| [`trcoff_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/trcoff_c.html) | Implemented — [`CSpice::disable_tracing`](src/error.rs#L121) |

## DAF — Double Precision Array Files

| C function | Status |
| --- | --- |
| [`dafac_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafac_c.html) | Unimplemented |
| [`dafbbs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafbbs_c.html) | Unimplemented |
| [`dafbfs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafbfs_c.html) | Unimplemented |
| [`dafcls_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafcls_c.html) | Unimplemented |
| [`dafcs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafcs_c.html) | Unimplemented |
| [`dafdc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafdc_c.html) | Unimplemented |
| [`dafec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafec_c.html) | Unimplemented |
| [`daffna_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/daffna_c.html) | Unimplemented |
| [`daffpa_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/daffpa_c.html) | Unimplemented |
| [`dafgda_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafgda_c.html) | Unimplemented |
| [`dafgh_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafgh_c.html) | Unimplemented |
| [`dafgn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafgn_c.html) | Unimplemented |
| [`dafgs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafgs_c.html) | Unimplemented |
| [`dafgsr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafgsr_c.html) | Unimplemented |
| [`dafhsf_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafhsf_c.html) | Unimplemented |
| [`dafopr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafopr_c.html) | Unimplemented |
| [`dafopw_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafopw_c.html) | Unimplemented |
| [`dafps_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafps_c.html) | Unimplemented |
| [`dafrda_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafrda_c.html) | Unimplemented |
| [`dafrfr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafrfr_c.html) | Unimplemented |
| [`dafrs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafrs_c.html) | Unimplemented |
| [`dafus_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dafus_c.html) | Unimplemented |

## DAS — Direct Access Segregated Files

| C function | Status |
| --- | --- |
| [`dasac_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasac_c.html) | Unimplemented |
| [`dasadc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasadc_c.html) | Unimplemented |
| [`dasadd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasadd_c.html) | Unimplemented |
| [`dasadi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasadi_c.html) | Unimplemented |
| [`dascls_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dascls_c.html) | Unimplemented |
| [`dasdc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasdc_c.html) | Unimplemented |
| [`dasec_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasec_c.html) | Unimplemented |
| [`dashfn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dashfn_c.html) | Unimplemented |
| [`dashfs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dashfs_c.html) | Unimplemented |
| [`daslla_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/daslla_c.html) | Unimplemented |
| [`dasllc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasllc_c.html) | Unimplemented |
| [`dasonw_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasonw_c.html) | Unimplemented |
| [`dasopr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasopr_c.html) | Unimplemented |
| [`dasops_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasops_c.html) | Unimplemented |
| [`dasopw_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasopw_c.html) | Unimplemented |
| [`dasrdc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasrdc_c.html) | Unimplemented |
| [`dasrdd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasrdd_c.html) | Unimplemented |
| [`dasrdi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasrdi_c.html) | Unimplemented |
| [`dasrfr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasrfr_c.html) | Unimplemented |
| [`dasudc_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasudc_c.html) | Unimplemented |
| [`dasudd_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasudd_c.html) | Unimplemented |
| [`dasudi_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dasudi_c.html) | Unimplemented |
| [`daswbr_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/daswbr_c.html) | Unimplemented |

## DLA — Doubly Linked Array Files

| C function | Status |
| --- | --- |
| [`dlabbs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlabbs_c.html) | Unimplemented |
| [`dlabfs_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlabfs_c.html) | Unimplemented |
| [`dlabns_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlabns_c.html) | Unimplemented |
| [`dlaens_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlaens_c.html) | Unimplemented |
| [`dlafns_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlafns_c.html) | Unimplemented |
| [`dlafps_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlafps_c.html) | Unimplemented |
| [`dlaopn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlaopn_c.html) | Unimplemented |

## Files, command line and toolkit information

| C function | Status |
| --- | --- |
| [`exists_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/exists_c.html) | Unimplemented |
| [`ftncls_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ftncls_c.html) | Unimplemented |
| [`getcml_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/getcml_c.html) | Unimplemented |
| [`getfat_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/getfat_c.html) | Unimplemented |
| [`prompt_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/prompt_c.html) | Unimplemented |
| [`putcml_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/putcml_c.html) | Unimplemented |
| [`rdtext_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/rdtext_c.html) | Unimplemented |
| [`tkvrsn_c`](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tkvrsn_c.html) | Unimplemented |
