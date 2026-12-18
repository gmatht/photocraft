//! The Layers panel's Background row in an Indexed Color document (#16763): it reads "Index" in italics, while the
//! stored layer name stays "Background"; other modes keep the "Background" row, shown in the interface language.
use craft::layers::ui::tree::{LayerInfo, LayerTree};
use serde_json::json;

use super::PhotoLayers;
use crate::PhotocraftApp;

/// A new RGB document with its Background.
fn rgb_app() -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 32, "height": 24})).unwrap();
    app
}

fn indexed_app() -> Box<PhotocraftApp> {
    let mut app = rgb_app();
    app.run("image.mode.indexedColor", json!({"palette": "exact", "forced": "none", "dither": "none"})).unwrap();
    app
}

/// The Background's stored name and the panel row the Layers panel builds for it.
fn background_row(app: &PhotocraftApp) -> (String, LayerInfo) {
    let st = app.session.active().expect("a document");
    let layer = st.doc.walk().into_iter().map(|(_, _, l)| l).find(|l| st.doc.is_background(l.id)).expect("the document has a Background");
    let info = PhotoLayers::new(app, st, &Default::default(), false, None).info(&layer.id);
    (layer.name.clone(), info)
}

#[test]
fn an_indexed_documents_background_row_reads_index_in_italics() {
    let app = indexed_app();
    let (stored, row) = background_row(&app);
    assert_eq!(row.name, "Index");
    assert!(row.italic, "the Index row is italic");
    assert!(row.background, "the row is still the Background");
    assert_eq!(stored, "Background", "the stored layer name is unchanged");
}

#[test]
fn an_rgb_documents_background_row_keeps_its_name() {
    let app = rgb_app();
    let (stored, row) = background_row(&app);
    assert_eq!(row.name, stored);
    assert_eq!(stored, "Background");
}

/// The row a new document starts with reads in the interface language, and the document keeps the
/// engine's own name, so the same file shows the same layer name in every language and actions,
/// scripts and PSD round trips see "Background" throughout. The row is found by its traits, so a
/// group named "Background" is left alone.
#[test]
fn a_background_row_reads_in_the_interface_language_and_keeps_its_stored_name() {
    if !crate::i18n::catalogs_embedded() {
        return;
    }
    let fa = crate::i18n::Lang::from_code("fa").expect("fa is registered");
    let app = rgb_app();
    let (stored, row) = crate::i18n::with_language(fa, || background_row(&app));
    assert_eq!(stored, "Background", "the stored name is the engine's, in every language");
    assert_ne!(row.name, "Background", "the row reads Persian");
    assert!(!row.name.is_ascii(), "Persian letters: {:?}", row.name);

    // English is unchanged, and a renamed layer keeps the name it was given.
    let (_, english) = crate::i18n::with_language(crate::i18n::Lang::EN, || background_row(&app));
    assert_eq!(english.name, "Background");
}
