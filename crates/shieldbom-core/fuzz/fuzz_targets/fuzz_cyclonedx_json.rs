#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    shieldbom_core::parser::fuzz_drive::cyclonedx_json(data);
});
