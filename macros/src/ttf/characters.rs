//! Utilities for filtering characters and tables out of a provided TTF font.

use skera::{DEFAULT_DROP_TABLES, DEFAULT_LAYOUT_FEATURES, Plan, SubsetFlags, subset_font};

use write_fonts::{
    read::{FontRef, collections::IntSet},
    types::{NameId, Tag},
};

/// Repackages the font to only include the specified unicode characters.
///
/// NOTE: For some reason this seems to drop some tables that ARE NOT in the
///  drop_tables set. This needs to be ran last, otherwise tables like `hmtx`
///  will be missing for other options.
pub(crate) fn filter_character_set(font_bytes: Vec<u8>, unicode_characters: &Vec<u32>) -> Vec<u8> {
    let font = FontRef::new(&font_bytes).unwrap();

    // The unicode characters to keep glyphs for.
    let mut unicode_set = IntSet::empty();
    for c in unicode_characters {
        unicode_set.insert(*c);
    }

    // Don't explicitly specify glyphs to keep, use unicode instead.
    let empty_set = IntSet::empty();

    let mut drop_tables = IntSet::empty();
    drop_tables.extend_unsorted(DEFAULT_DROP_TABLES.iter().copied());

    // Removes extra glyph data that we don't need.
    drop_tables.insert(Tag::new(b"fpgm"));
    drop_tables.insert(Tag::new(b"prep"));
    drop_tables.insert(Tag::new(b"cvt "));
    drop_tables.insert(Tag::new(b"hdmx"));
    drop_tables.insert(Tag::new(b"LTSH"));
    drop_tables.insert(Tag::new(b"GPOS"));
    drop_tables.insert(Tag::new(b"kern"));

    // Drop the GSUB table, otherwise non-unicode ligature characters get
    // pulled back into the glyph set even though they aren't requested.
    drop_tables.insert(Tag::new(b"GSUB"));

    let mut name_ids = IntSet::<NameId>::empty();
    name_ids.insert_range(NameId::from(0)..=NameId::from(6));

    let mut name_languages = IntSet::<u16>::empty();
    name_languages.insert(0x0409);

    let mut layout_features = IntSet::empty();
    layout_features.extend_unsorted(DEFAULT_LAYOUT_FEATURES.iter().copied());

    // Default to all scripts.
    let layout_scripts = IntSet::<Tag>::all();

    let plan = Plan::new(
        &empty_set,
        &unicode_set,
        &font,
        SubsetFlags::SUBSET_FLAGS_DEFAULT,
        &drop_tables,
        &layout_scripts,
        &layout_features,
        &name_ids,
        &name_languages,
    );

    // Return the modified TTF font bytes back to the caller.
    return subset_font(&font, &plan).unwrap();
}
