#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    bomscan_core::parser::fuzz_drive::spdx_tag_value(data);
});
