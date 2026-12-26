use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{DeriveInput, Field, Ident, Index};

use crate::util;


pub(crate) fn expand_derive(input: DeriveInput) -> syn::Result<TokenStream> {
    let fields = util::get_struct_fields(&input.data)?;

    let with_trait = util::CratePaths::new().app_with();
    let name = input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let with_impls = fields.iter().enumerate().filter_map(|(i, field)| match is_excluded(field) {
        Ok(true) => None,
        Ok(false) => {
             let field_name = field
                .ident
                .as_ref()
                .map_or_else(|| Index::from(i).to_token_stream(), Ident::to_token_stream);
            let field_ty = &field.ty;
            Some(Ok(quote! {
                impl #impl_generics #with_trait<#field_ty> for #name #ty_generics #where_clause {
                    #[inline]
                    fn with_ref(&self) -> &#field_ty { &self.#field_name }
                    #[inline]
                    fn with_mut(&mut self) -> &mut #field_ty { &mut self.#field_name }
                }
            }))
        }
        Err(err) => Some(Err(err)),
    });

    with_impls.collect()
}


fn is_excluded(field: &Field) -> syn::Result<bool> {
    let mut excluded = false;

    for attr in &field.attrs {
        if !attr.path().is_ident("with") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("exclude") {
                excluded = true;
                Ok(())
            }
            else {
                Err(meta.error("expected `exclude`, e.g. `#[with(exclude)]`"))
            }
        })?;
    }

    Ok(excluded)
}
