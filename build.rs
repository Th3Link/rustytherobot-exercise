fn main() {
    cc::Build::new().file("c/battery.c").compile("battery");
}
