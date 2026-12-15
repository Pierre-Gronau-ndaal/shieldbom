use hongg::fuzz;

fn main() {
    loop {
        fuzz!(|data: &[u8]| {
            shieldbom_core::parser::fuzz_drive::cyclonedx_json(data);
        });
    }
}
