use slah_core::localization::Localizer;
use slah_core::settings::Settings;
use slah_windows::system_language;

pub fn localizer() -> Localizer {
    let language = Settings::load().map(|settings| settings.language).unwrap_or_else(system_language::preferred);
    Localizer::new(language)
}
