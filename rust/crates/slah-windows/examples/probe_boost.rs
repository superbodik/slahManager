use slah_windows::boost::VibranceBooster;

fn main() {
    println!("screen vibrance: {:?}", VibranceBooster::screen_percent());
    println!("normalize: {}", slah_windows::boost::normalize_name("\"D:\\Games\\cs2.exe\".exe"));
}
