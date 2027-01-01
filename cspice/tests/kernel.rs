// Run in a separate process so clear() cannot invalidate the unit tests' shared kernels.
#[test]
fn inspect_and_clear_kernels() {
    let spice = cspice::CSpice::acquire();
    let kernels = spice.kernels();
    let meta = c"test_data/testkernel.txt";
    let spk = c"test_data/de432s.bsp";

    kernels.furnish(meta).unwrap();
    let all = kernels.loaded("ALL").unwrap();
    assert_eq!(all.len(), 10);
    assert_eq!(all[0].file.as_c_str(), meta);
    assert_eq!(all[0].source, None);
    assert_eq!(all[1].kind, c"TEXT");
    assert_eq!(all[1].handle, None);
    assert_eq!(all[2].file.as_c_str(), spk);
    assert_eq!(all[2].source.as_ref(), Some(&all[0].file));
    assert!(all[2].handle.is_some());
    assert_eq!(kernels.total("SPK CK").unwrap(), 2);
    assert_eq!(kernels.loaded("SPK").unwrap(), &all[2..4]);
    assert_eq!(kernels.total("DSK").unwrap(), 1);
    assert_eq!(kernels.info(spk).unwrap().as_ref(), Some(&all[2]));

    kernels.clear().unwrap();
    assert_eq!(kernels.total("ALL").unwrap(), 0);
    assert!(kernels.loaded("ALL").unwrap().is_empty());
    assert_eq!(kernels.info(spk).unwrap(), None);
}
