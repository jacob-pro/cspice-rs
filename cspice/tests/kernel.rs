use cspice::string::{IntoSpiceStr, SpiceString};

// Run in a separate process so clear() cannot invalidate the unit tests' shared kernels.
#[test]
fn inspect_and_clear_kernels() {
    let spice = cspice::CSpice::acquire();
    let kernels = spice.kernels();
    let meta = SpiceString::from("test_data/testkernel.txt");
    let spk = SpiceString::from("test_data/de432s.bsp");

    assert!(std::ptr::eq((&meta).into_spice_str(), &*meta));
    kernels.furnish(&meta).unwrap();
    let all = kernels.loaded("ALL").unwrap();
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].file, meta);
    assert_eq!(all[0].source, None);
    assert_eq!(all[1].kind, "TEXT");
    assert_eq!(all[1].handle, None);
    assert_eq!(all[2].file, spk);
    assert_eq!(all[2].source.as_ref(), Some(&all[0].file));
    assert!(all[2].handle.is_some());
    assert_eq!(kernels.total("SPK CK").unwrap(), 1);
    assert_eq!(kernels.loaded("SPK").unwrap(), &all[2..]);
    assert_eq!(kernels.info(&spk).unwrap().as_ref(), Some(&all[2]));

    let ptr = meta.0.as_ptr();
    let info = kernels.info(meta).unwrap().unwrap();
    assert_eq!(info.file.0.as_ptr(), ptr);

    kernels.clear().unwrap();
    assert_eq!(kernels.total("ALL").unwrap(), 0);
    assert!(kernels.loaded("ALL").unwrap().is_empty());
    assert_eq!(kernels.info(&spk).unwrap(), None);
}
