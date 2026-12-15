use afl::fuzz;

fn main() {
    // No outer loop: afl::fuzz! owns the persistent-mode loop.
    fuzz!(|data: &[u8]| {
        shieldbom_core::parser::fuzz_drive::cyclonedx_json(data);
    });
}
