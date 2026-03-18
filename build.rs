use std::process::Command;

fn main() {
    let shaders = ["vertex.vert", "fragment.frag"];

    for shader in shaders {
        let input = format!("shaders/{}", shader);
        let output = format!("shaders/{}.spv", shader);

        Command::new("glslc")
            .args([&input, "-o", &output])
            .status()
            .expect("glslc should be installed");

        // tell cargo to rerun if shader changes
        println!("cargo:rerun-if-changed={}", input);
    }
}
