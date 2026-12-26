//! Works out the studio that shiny things reflect and packs it into assets/studio.z, after a change to `studio()`:
//! cargo run --release --example studio
use std::io::Write;
fn main() {
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::best());
    z.write_all(&bloomfall::gpu::halves(&bloomfall::studio::studio())).unwrap();
    std::fs::write("assets/studio.z", z.finish().unwrap()).unwrap();
}
