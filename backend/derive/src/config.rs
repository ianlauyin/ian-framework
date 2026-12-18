use proc_macro2::TokenStream;
use quote::quote;
use syn::Data;
use syn::DeriveInput;
use syn::Error;
use syn::Fields;
use syn::LitStr;
use syn::Result;

// ian-project-lint-ignore app-error-result-type: a derive macro gives a `syn::Error` to the compiler
pub(crate) fn expand_config(input: &DeriveInput) -> Result<TokenStream> {
    let struct_ident = &input.ident;
    let Data::Struct(data_struct) = &input.data else {
        return Err(Error::new_spanned(
            struct_ident,
            "Config can only be derived for structs with named fields",
        ));
    };
    let Fields::Named(named_fields) = &data_struct.fields else {
        return Err(Error::new_spanned(
            struct_ident,
            "Config can only be derived for structs with named fields",
        ));
    };

    let mut reads = Vec::new();
    let mut idents = Vec::new();
    for field in &named_fields.named {
        let Some(ident) = &field.ident else {
            continue;
        };
        let mut read = None;
        for attr in &field.attrs {
            if !attr.path().is_ident("config") {
                continue;
            }
            attr.parse_nested_meta(|meta| {
                if read.is_some() {
                    return Err(meta.error("a field has one source"));
                }
                let secret = meta.path.is_ident("secret");
                if !secret && !meta.path.is_ident("env") {
                    return Err(meta.error("use `env = \"NAME\"` or `secret = \"NAME\"`"));
                }
                let name: LitStr = meta.value()?.parse()?;
                read = Some(if secret {
                    quote! { ::ian_framework_backend::config::load_secret_field(#name, errors).await }
                } else {
                    quote! { ::ian_framework_backend::config::load_env_field(#name, errors) }
                });
                Ok(())
            })?;
        }
        let Some(read) = read else {
            return Err(Error::new_spanned(
                ident,
                "add `#[config(env = \"NAME\")]` or `#[config(secret = \"NAME\")]`",
            ));
        };
        reads.push(quote! { let #ident = #read; });
        idents.push(ident);
    }

    Ok(quote! {
        #[automatically_derived]
        impl ::ian_framework_backend::config::AppConfig for #struct_ident {
            async fn load(
                errors: &mut ::std::vec::Vec<::ian_framework_backend::app_error::AppError>,
            ) -> ::std::option::Option<Self> {
                #(#reads)*
                ::std::option::Option::Some(Self { #(#idents: #idents?),* })
            }
        }
    })
}
