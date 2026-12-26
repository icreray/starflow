use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Data, DataStruct, Field, Fields, Ident, punctuated::Punctuated, token::Comma};


macro_rules! spanned_error {
    ($message:literal) => {
        Err(syn::Error::new(proc_macro2::Span::call_site(), $message))
    };
    ($span:expr, $message:expr) => {
        Err(syn::Error::new_spanned($span, $message))
    };
}

pub(crate) fn get_struct_fields(data: &Data) -> syn::Result<&Punctuated<Field, Comma>> {
    match data {
        Data::Struct(DataStruct {
            fields: Fields::Named(fields),
            ..
        }) => Ok(&fields.named),
        Data::Struct(DataStruct {
            fields: Fields::Unnamed(fields),
            ..
        }) => Ok(&fields.unnamed),
        _ => spanned_error!("Only structs are supported")
    }
}


pub(crate) struct CratePaths {
    path: TokenStream
}

impl CratePaths {
    pub(crate) fn new() -> Self {
        Self {
            path: match crate_name("starflow_core") {
                // Used inside `starflow_core` itself (src/ or unit tests)
                Ok(FoundCrate::Itself) => quote!(crate),
                // Used by an external crate, integration test, or example (even if renamed)
                Ok(FoundCrate::Name(name)) => {
                    let ident = Ident::new(&name, Span::call_site());
                    quote!(::#ident)
                }
                // Fallback if re-exported through a facade crate
                Err(_) => quote!(::starflow_core)
            }
        }
    }

    pub(crate) fn app_with(&self) -> TokenStream {
        let path = &self.path;
        quote! {#path::app::With}
    }
}
