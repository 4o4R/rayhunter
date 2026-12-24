use telcom_parser::decode;
use telcom_parser::lte_rrc::{
    BCCH_BCH_Message, BCCH_DL_SCH_Message, DL_CCCH_Message, DL_DCCH_Message, PCCH_Message,
    UL_CCCH_Message, UL_DCCH_Message,
};

#[test]
fn empty_buffers_return_uper_decode_error() {
    assert!(decode::<BCCH_BCH_Message>(&[]).is_err());
    assert!(decode::<BCCH_DL_SCH_Message>(&[]).is_err());
    assert!(decode::<DL_CCCH_Message>(&[]).is_err());
    assert!(decode::<DL_DCCH_Message>(&[]).is_err());
    assert!(decode::<PCCH_Message>(&[]).is_err());
    assert!(decode::<UL_CCCH_Message>(&[]).is_err());
    assert!(decode::<UL_DCCH_Message>(&[]).is_err());
}

#[test]
fn valid_mib_decodes_cleanly() {
    // 3-byte LTE MasterInformationBlock (MIB):
    // dl-Bandwidth = n50 (3), phich-Duration = normal (0), phich-Resource = one (2),
    // systemFrameNumber = 0x12, spare = 0
    let mib_bytes: [u8; 3] = [0x68, 0x48, 0x00];
    let decoded = decode::<BCCH_BCH_Message>(&mib_bytes);
    assert!(
        decoded.is_ok(),
        "expected valid MIB to decode, got {decoded:?}"
    );
}

#[test]
fn truncated_mib_fails_gracefully() {
    // MIB requires 24 bits (3 bytes); 1 byte must fail without panicking
    assert!(decode::<BCCH_BCH_Message>(&[0x68]).is_err());
}

#[test]
fn fuzz_short_inputs_never_panic() {
    let samples: &[&[u8]] = &[
        &[0x00],
        &[0xff],
        &[0x00, 0x00],
        &[0xff, 0xff],
        &[0xaa, 0x55, 0xaa, 0x55],
    ];
    for sample in samples {
        let _ = decode::<BCCH_DL_SCH_Message>(sample);
        let _ = decode::<DL_CCCH_Message>(sample);
        let _ = decode::<DL_DCCH_Message>(sample);
        let _ = decode::<UL_DCCH_Message>(sample);
    }
}
