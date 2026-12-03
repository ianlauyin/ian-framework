use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, Ident, LitStr, Type, parse_macro_input};

#[proc_macro_derive(Model, attributes(model))]
pub fn derive_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_model(&input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

struct ModelField<'a> {
    ident: &'a Ident,
    ty: &'a Type,
    column: String,
    pk: bool,
    generated: bool,
    json: bool,
}

fn expand_model(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let struct_ident = &input.ident;
    let vis = &input.vis;
    let table_name = parse_table_name(input)?;
    let fields = parse_fields(input)?;

    let columns_struct_ident = format_ident!("{struct_ident}Columns");
    let all_columns: Vec<&str> = fields.iter().map(|f| f.column.as_str()).collect();
    let pk_fields: Vec<&ModelField<'_>> = fields.iter().filter(|f| f.pk).collect();
    let pk_columns: Vec<&str> = pk_fields.iter().map(|f| f.column.as_str()).collect();
    let insert_fields: Vec<&ModelField<'_>> = fields.iter().filter(|f| !f.generated).collect();
    let insert_columns: Vec<&str> = insert_fields.iter().map(|f| f.column.as_str()).collect();

    let columns_struct = build_columns_struct(vis, struct_ident, &columns_struct_ident, &fields);
    let from_row_impl = build_from_row_impl(struct_ident, &fields);
    let col_struct_inits = fields.iter().map(|f| {
        let ident = f.ident;
        let col = &f.column;
        quote! { #ident: ::ian_framework_rs::db::Column::new(#col) }
    });
    let push_insert_binds = insert_fields.iter().map(|f| {
        let ident = f.ident;
        if f.json {
            quote! {
                separated.push_bind(::ian_framework_rs::db::Json(&self.#ident));
            }
        } else {
            quote! {
                separated.push_bind(&self.#ident);
            }
        }
    });
    let (pk_type, push_pk_body) = build_pk_tokens(&pk_fields);

    Ok(quote! {
        #columns_struct
        #from_row_impl

        #[automatically_derived]
        impl ::ian_framework_rs::db::Model for #struct_ident {
            type Columns = #columns_struct_ident;
            type PrimaryKey = #pk_type;

            const TABLE: &'static str = #table_name;
            const COLUMNS: &'static [&'static str] = &[#(#all_columns),*];
            const PRIMARY_KEY: &'static [&'static str] = &[#(#pk_columns),*];
            const INSERT_COLUMNS: &'static [&'static str] = &[#(#insert_columns),*];
            const COL: Self::Columns = #columns_struct_ident {
                #(#col_struct_inits,)*
            };

            fn push_insert_values(
                &self,
                separated: &mut ::ian_framework_rs::db::__private::Separated<'_>,
            ) {
                #(#push_insert_binds)*
            }

            fn push_pk_filter(
                pk: Self::PrimaryKey,
                builder: &mut ::ian_framework_rs::db::__private::PgQueryBuilder,
            ) {
                #push_pk_body
            }
        }
    })
}

fn parse_fields(input: &DeriveInput) -> syn::Result<Vec<ModelField<'_>>> {
    let struct_ident = &input.ident;
    let Data::Struct(data_struct) = &input.data else {
        return Err(syn::Error::new_spanned(
            struct_ident,
            "Model can only be derived for structs with named fields",
        ));
    };
    let Fields::Named(named_fields) = &data_struct.fields else {
        return Err(syn::Error::new_spanned(
            struct_ident,
            "Model can only be derived for structs with named fields",
        ));
    };

    let mut fields = Vec::with_capacity(named_fields.named.len());
    for field in &named_fields.named {
        let Some(ident) = field.ident.as_ref() else {
            return Err(syn::Error::new_spanned(field, "expected named field"));
        };
        fields.push(parse_field(field, ident)?);
    }

    if fields.is_empty() {
        return Err(syn::Error::new_spanned(
            struct_ident,
            "Model struct must have at least one field",
        ));
    }

    Ok(fields)
}

fn build_columns_struct(
    vis: &syn::Visibility,
    struct_ident: &Ident,
    columns_struct_ident: &Ident,
    fields: &[ModelField<'_>],
) -> proc_macro2::TokenStream {
    let col_struct_fields = fields.iter().map(|f| {
        let ident = f.ident;
        let ty = f.ty;
        if f.json {
            quote! { #vis #ident: ::ian_framework_rs::db::Column<#struct_ident, ::ian_framework_rs::db::Json<#ty>> }
        } else {
            quote! { #vis #ident: ::ian_framework_rs::db::Column<#struct_ident, #ty> }
        }
    });

    quote! {
        #[derive(Clone, Copy)]
        #vis struct #columns_struct_ident {
            #(#col_struct_fields,)*
        }
    }
}

fn build_from_row_impl(
    struct_ident: &Ident,
    fields: &[ModelField<'_>],
) -> proc_macro2::TokenStream {
    let from_row_fields = fields.iter().map(|f| {
        let ident = f.ident;
        let ty = f.ty;
        let col = &f.column;
        if f.json {
            quote! {
                #ident: ::ian_framework_rs::db::__private::Row::try_get::<::ian_framework_rs::db::Json<#ty>, _>(row, #col)?.0
            }
        } else {
            quote! {
                #ident: ::ian_framework_rs::db::__private::Row::try_get(row, #col)?
            }
        }
    });

    quote! {
        #[automatically_derived]
        impl<'r> ::ian_framework_rs::db::FromRow<'r, ::ian_framework_rs::db::PgRow> for #struct_ident {
            fn from_row(
                row: &'r ::ian_framework_rs::db::PgRow,
            ) -> ::core::result::Result<Self, ::ian_framework_rs::db::__private::SqlxError> {
                ::core::result::Result::Ok(Self {
                    #(#from_row_fields,)*
                })
            }
        }
    }
}

fn build_pk_tokens(
    pk_fields: &[&ModelField<'_>],
) -> (proc_macro2::TokenStream, proc_macro2::TokenStream) {
    match pk_fields {
        [] => (
            quote! { () },
            quote! {
                let _ = pk;
                let _ = builder;
            },
        ),
        [single] => {
            let ty = single.ty;
            let col = &single.column;
            let push = if single.json {
                quote! {
                    builder.push("\"");
                    builder.push(#col);
                    builder.push("\" = ");
                    builder.push_bind(::ian_framework_rs::db::Json(pk));
                }
            } else {
                quote! {
                    builder.push("\"");
                    builder.push(#col);
                    builder.push("\" = ");
                    builder.push_bind(pk);
                }
            };
            (quote! { #ty }, push)
        }
        many => {
            let types = many.iter().map(|f| f.ty);
            let tuple_idents: Vec<Ident> = (0..many.len())
                .map(|i| Ident::new(&format!("pk_{i}"), Span::call_site()))
                .collect();
            let pushes = many
                .iter()
                .zip(&tuple_idents)
                .enumerate()
                .map(|(i, (f, var))| {
                    let col = &f.column;
                    let sep = if i > 0 {
                        quote! { builder.push(" AND "); }
                    } else {
                        quote! {}
                    };
                    if f.json {
                        quote! {
                            #sep
                            builder.push("\"");
                            builder.push(#col);
                            builder.push("\" = ");
                            builder.push_bind(::ian_framework_rs::db::Json(#var));
                        }
                    } else {
                        quote! {
                            #sep
                            builder.push("\"");
                            builder.push(#col);
                            builder.push("\" = ");
                            builder.push_bind(#var);
                        }
                    }
                });
            (
                quote! { (#(#types,)*) },
                quote! {
                    let (#(#tuple_idents,)*) = pk;
                    #(#pushes)*
                },
            )
        }
    }
}

fn parse_table_name(input: &DeriveInput) -> syn::Result<String> {
    let mut table: Option<String> = None;
    for attr in &input.attrs {
        if !attr.path().is_ident("model") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("table") {
                if table.is_some() {
                    return Err(meta.error("duplicate `table` attribute"));
                }
                let value: LitStr = meta.value()?.parse()?;
                let name = value.value();
                if name.is_empty() {
                    return Err(syn::Error::new_spanned(
                        value,
                        "table name must not be empty",
                    ));
                }
                table = Some(name);
                return Ok(());
            }
            Err(meta.error("unknown model attribute; expected `table = \"...\"`"))
        })?;
    }
    Ok(table.unwrap_or_else(|| to_snake_case(&input.ident.to_string())))
}

fn parse_field<'a>(field: &'a syn::Field, ident: &'a Ident) -> syn::Result<ModelField<'a>> {
    let mut column: Option<String> = None;
    let mut pk = false;
    let mut generated = false;
    let mut json = false;

    for attr in &field.attrs {
        if !attr.path().is_ident("model") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("pk") {
                pk = true;
                return Ok(());
            }
            if meta.path.is_ident("generated") {
                generated = true;
                return Ok(());
            }
            if meta.path.is_ident("json") {
                json = true;
                return Ok(());
            }
            if meta.path.is_ident("column") {
                if column.is_some() {
                    return Err(meta.error("duplicate `column` attribute"));
                }
                let value: LitStr = meta.value()?.parse()?;
                let name = value.value();
                if name.is_empty() {
                    return Err(syn::Error::new_spanned(
                        value,
                        "column name must not be empty",
                    ));
                }
                column = Some(name);
                return Ok(());
            }
            Err(meta.error(
                "unknown field attribute; expected `pk`, `generated`, `json`, or `column = \"...\"`",
            ))
        })?;
    }

    let raw_name = ident.to_string();
    let default_col = raw_name.strip_prefix("r#").unwrap_or(&raw_name).to_owned();

    Ok(ModelField {
        ident,
        ty: &field.ty,
        column: column.unwrap_or(default_col),
        pk,
        generated,
        json,
    })
}

fn to_snake_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (idx, ch) in name.chars().enumerate() {
        if ch.is_uppercase() {
            if idx > 0 {
                out.push('_');
            }
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        } else {
            out.push(ch);
        }
    }
    out
}
