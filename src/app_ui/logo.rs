use ledger_device_sdk::include_gif;

#[cfg(any(
    ledger_device = "stax",
    ledger_device = "flex",
    ledger_device = "apex_p"
))]
use ledger_device_sdk::nbgl::NbglGlyph;
#[cfg(any(ledger_device = "nanox", ledger_device = "nanosplus"))]
use ledger_device_sdk::ui::bitmaps::Glyph;

#[cfg(any(ledger_device = "stax", ledger_device = "flex"))]
pub const NEAR_LOGO: NbglGlyph =
    NbglGlyph::from_include(include_gif!("icons/app_near_64px.gif", NBGL));
#[cfg(ledger_device = "apex_p")]
pub const NEAR_LOGO: NbglGlyph =
    NbglGlyph::from_include(include_gif!("icons/app_near_48px.png", NBGL));
#[cfg(ledger_device = "nanosplus")]
pub const NEAR_LOGO: Glyph = Glyph::from_include(include_gif!("icons/app_near_14px.gif"));
#[cfg(ledger_device = "nanox")]
pub const NEAR_LOGO: Glyph = Glyph::from_include(include_gif!("icons/app_near_14px.gif"));

/// The secure SDK's warning glyph (`lib_nbgl/glyphs`), shown on blind-signing screens.
#[cfg(any(ledger_device = "stax", ledger_device = "flex"))]
pub const WARNING_GLYPH: NbglGlyph =
    NbglGlyph::from_include(include_gif!("icons/warning_64px.gif", NBGL));
#[cfg(ledger_device = "apex_p")]
pub const WARNING_GLYPH: NbglGlyph =
    NbglGlyph::from_include(include_gif!("icons/warning_48px.gif", NBGL));
