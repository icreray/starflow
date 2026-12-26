mod util;
mod with;

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};


#[proc_macro_derive(With, attributes(with))]
pub fn derive_app_with(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    with::expand_derive(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
