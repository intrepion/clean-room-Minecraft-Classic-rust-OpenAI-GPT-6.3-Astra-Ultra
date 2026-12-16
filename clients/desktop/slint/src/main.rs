fn main() -> Result<(), String> {
    windkiln_desktop::run(windkiln_slint::SlintPanel::create()?)
}
