use hongg::fuzz;

fn main() {
    loop {
        fuzz!(|data: &[u8]| {
            shieldbom_core::parser::fuzz_drive::spdx_tag_value(data);
        });
    }
}
