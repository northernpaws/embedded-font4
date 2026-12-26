extern crate proc_macro;
use proc_macro::TokenStream;

use darling::{Error, FromMeta, ast::NestedMeta};
use syn::{Expr, ExprLit, ExprRange, Lit, RangeLimits};

use crate::rasterize::rasterize_to_rust;

mod ttf;

mod rasterize;

#[derive(Default, Debug, Clone, FromMeta, PartialEq, Eq)]
#[darling(default)]
struct Features {
    /// Reduces the width and horizontal advance on
    /// numerical (and some punctuation) characters.
    ///
    /// Useful for displaying long numeric values on
    /// small displays with limited width.
    condense_numerics: Option<bool>,
}

#[derive(Default, Debug, FromMeta)]
struct FontArgs {
    /// Sets the name of the resulting font.
    name: String,

    /// Path to the font file to embed.
    path: String,

    /// Sets the font size in pixels.
    size: Option<u8>,

    /// Specifies the characters to retain in the font.
    ///
    /// This is appended with other characterset options.
    character_set: Option<Vec<u32>>,

    /// Allows a user to specify one or more numeric ranges
    /// of characters to use as a character set.
    ///
    /// This is appended with other characterset options.
    #[darling(rename = "character_range", multiple)]
    character_ranges: Vec<ExprRange>,

    /// Allows a user to specify a characters to use in the character set.
    ///
    /// This is appended with other characterset options.
    #[darling(rename = "character", multiple)]
    characters: Vec<u32>,

    /// Font processing features to use.
    features: Option<Features>,
}

/// Performs compile-time modification and 4-bit rasterization of the supplied font.
///
/// ```
/// embed_font!(
///     name = "UI_BOLD",
///     path = "fonts/JetBrainsMono-Bold.ttf",
///     size = 46,
///     // Unicode ASCII Characters
///     // ref: https://www.rapidtables.com/code/text/unicode-characters.html
///     character_range = 0x0020..0x007E
/// );
/// ```
///
/// The `condense_numerics` feature can be used to trim extra whitespace from around
/// numerical and punctuation characters for more efficient display of long numerical
/// sequences on space-constrained devices:
///
/// ```
/// embed_font!(
///     name = "FREQ",
///     path = "fonts/JetBrainsMono-Bold.ttf",
///     size = 46,
///     // Unicode ASCII Numerics
///     // ref: https://www.rapidtables.com/code/text/unicode-characters.html
///     character_range = 0x002D..0x003A,
///
///     features(
///         condense_numerics = true
///     )
/// );
/// ```
#[proc_macro]
pub fn embed_font(args: TokenStream) -> TokenStream {
    let attr_args = match NestedMeta::parse_meta_list(args.into()) {
        Ok(v) => v,
        Err(e) => return Error::from(e).write_errors().into(),
    };

    let mut parsed_args = match FontArgs::from_list(&attr_args) {
        Ok(v) => v,
        Err(e) => return e.write_errors().into(),
    };

    // Assemble all the character set options into one final list.
    let mut unicode_characters: Vec<u32> = Vec::new();

    if let Some(character_set) = &mut parsed_args.character_set {
        unicode_characters.append(character_set);
    }

    // Convert any declared character ranges into a literal vector of character codes.
    for character_range in parsed_args.character_ranges {
        unicode_characters.append(&mut expr_range_to_u32_vec(&character_range).unwrap());
    }

    // Add any individual characters to the set.
    unicode_characters.append(&mut parsed_args.characters);

    // Sort the characters.
    //
    // This becomes important later when doing run-length encoding
    // on unicode-to-glyph mappings. If they aren't sorted, then
    // we end up with fragmented runs and more data then is needed.
    //
    // This needs to be done before the font processing so that the
    // resulting gifs in the rasterization step are encoded in the
    // same order as the unicode codepoints in this list.
    unicode_characters.sort();

    let mut ttf_bytes = std::fs::read(&parsed_args.path).unwrap();

    if let Some(features) = &parsed_args.features {
        // If enabled, reduce the horizontal glyph advance and character width to
        // condense numeric and some punctuation characters together.
        if let Some(condense_numerics) = features.condense_numerics
            && condense_numerics
        {
            ttf_bytes = ttf::condense_numerics(ttf_bytes, 540);
        }
    }

    // Filter out all the non-unicode characters that we're not interested in.
    //
    // NOTE: For some reason this seems to drop some tables that ARE NOT in the
    //  drop_tables set. This needs to be ran last, otherwise tables like `hmtx`
    //  will be missing for other options.
    ttf_bytes = ttf::filter_character_set(ttf_bytes, &unicode_characters);

    // Take in our modified font, and rasterize it to 4-bit per pixel format, and convert
    // that into slices and structs as a TokenStream we can directly embed in Rust.
    let output = rasterize_to_rust(
        parsed_args.name,
        ttf_bytes,
        parsed_args.size.unwrap_or(12),
        unicode_characters,
    );

    output.into()
}

/// Converts a syn::ExprRange into it's literal bounds, and
/// then collect the integers in that range into a Vec.
fn expr_range_to_u32_vec(range: &ExprRange) -> Result<Vec<u32>, syn::Error> {
    // Ensure that we have a start range, rejecting open ranges (..10).
    let start_expr = range
        .start
        .as_deref()
        .ok_or_else(|| syn::Error::new_spanned(range, "range must have a start bound"))?;

    // Ensurse that we have an end range, rejecting open ranges (0..).
    let end_expr = range
        .end
        .as_deref()
        .ok_or_else(|| syn::Error::new_spanned(range, "range must have an end bound"))?;

    // Parse the expressions as u32 literals.
    let start = parse_u32_lit(start_expr)?;
    let end = parse_u32_lit(end_expr)?;

    // Collect the decoded ranges into a Vec.
    let values = match range.limits {
        RangeLimits::HalfOpen(_) => (start..end).collect(),
        RangeLimits::Closed(_) => (start..=end).collect(),
    };

    Ok(values)
}

fn parse_u32_lit(expr: &Expr) -> Result<u32, syn::Error> {
    if let Expr::Lit(ExprLit {
        lit: Lit::Int(lit_int),
        ..
    }) = expr
    {
        lit_int.base10_parse::<u32>()
    } else {
        Err(syn::Error::new_spanned(
            expr,
            "expected a u32 integer literal",
        ))
    }
}
