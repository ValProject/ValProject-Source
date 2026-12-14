fn main() {
    println!("cargo:rustc-cdylib-link-arg=/NOIMPLIB");
    println!("cargo:rustc-cdylib-link-arg=/NOEXP");
}
