//! Also visit records and Evolution directly so the first CRC is not a fuzz barrier.
#![no_main]
use decode::{mat::{self, MatPcmBack, MatPcmDecoded, MatPcmFront}, DecodeConfig, MatPart};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = mat::parse(data);
    let _ = mat::Section::parse(data);
    let _ = decode::mat_objects::evolution_at(data, 0);
    let mut front = MatPcmFront::new();
    let mut back = MatPcmBack::new(DecodeConfig::default());
    let mut decoded = MatPcmDecoded::default();
    for part in [MatPart::Whole, MatPart::Rest] {
        let _ = front.decode(part, data, &mut decoded);
        let _ = back.place(&decoded, 0, 1, &mut |scene| assert!(scene.is_consistent()));
    }
});
