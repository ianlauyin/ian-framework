use proc_macro2::TokenStream;
use quote::quote;
use syn::Data;
use syn::DeriveInput;
use syn::Error;
use syn::Field;
use syn::Fields;
use syn::Ident;
use syn::LitStr;
use syn::Result;
use syn::Type;

struct ModelField<'a> {
    ident: &'a Ident,
    ty: &'a Type,
    column: String,
    generated: bool,
    json: bool,
    pk: bool,
}

// ian-lint-ignore --rule result-type: a derive macro gives a `syn::Error` to the compiler
pub(crate) fn expand_model(input: &DeriveInput) -> Result<TokenStream> {
    let struct_ident = &input.ident;
    let vis = &input.vis;
    let table_name = parse_table_name(input)?;
    let fields = parse_fields(input)?;

    let all_columns: Vec<&str> = fields.iter().map(|f| f.column.as_str()).collect();
    let insert_fields: Vec<&ModelField<'_>> = fields.iter().filter(|f| !f.generated).collect();
    let insert_columns: Vec<&str> = insert_fields.iter().map(|f| f.column.as_str()).collect();
    let pk_columns: Vec<&str> = fields
        .iter()
        .filter(|f| f.pk)
        .map(|f| f.column.as_str())
        .collect();

    let column_consts = fields.iter().map(|f| {
        let ident = f.ident;
        let ty = f.ty;
        let col = &f.column;
        if f.json {
            quote! {
                #[allow(non_upper_case_globals)]
                #vis const #ident: ::ian_framework_rs::db::Column<Self, ::ian_framework_rs::db::Json<#ty>> =
                    ::ian_framework_rs::db::Column::new(#col);
            }
        } else {
            quote! {
                #[allow(non_upper_case_globals)]
                #vis const #ident: ::ian_framework_rs::db::Column<Self, #ty> =
                    ::ian_framework_rs::db::Column::new(#col);
            }
        }
    });

    let from_row_impl = build_from_row_impl(struct_ident, &fields);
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

    Ok(quote! {
        #[automatically_derived]
        #[allow(clippy::multiple_inherent_impl)]
        impl #struct_ident {
            #(#column_consts)*
        }

        #from_row_impl

        #[automatically_derived]
        impl ::ian_framework_rs::db::Model for #struct_ident {
            const TABLE: &'static str = #table_name;
            const COLUMNS: &'static [&'static str] = &[#(#all_columns),*];
            const INSERT_COLUMNS: &'static [&'static str] = &[#(#insert_columns),*];
            const PK_COLUMNS: &'static [&'static str] = &[#(#pk_columns),*];

            fn push_insert_values(
                &self,
                separated: &mut ::ian_framework_rs::db::__private::Separated<'_>,
            ) {
                #(#push_insert_binds)*
            }
        }
    })
}

// ian-lint-ignore --rule result-type: a derive macro gives a `syn::Error` to the compiler
fn parse_fields(input: &DeriveInput) -> Result<Vec<ModelField<'_>>> {
    let struct_ident = &input.ident;
    let Data::Struct(data_struct) = &input.data else {
        return Err(Error::new_spanned(
            struct_ident,
            "Model can only be derived for structs with named fields",
        ));
    };
    let Fields::Named(named_fields) = &data_struct.fields else {
        return Err(Error::new_spanned(
            struct_ident,
            "Model can only be derived for structs with named fields",
        ));
    };

    let mut fields = Vec::with_capacity(named_fields.named.len());
    for field in &named_fields.named {
        let Some(ident) = field.ident.as_ref() else {
            return Err(Error::new_spanned(field, "expected named field"));
        };
        fields.push(parse_field(field, ident)?);
    }

    if fields.is_empty() {
        return Err(Error::new_spanned(
            struct_ident,
            "Model struct must have at least one field",
        ));
    }

    Ok(fields)
}

fn build_from_row_impl(struct_ident: &Ident, fields: &[ModelField<'_>]) -> TokenStream {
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

// ian-lint-ignore --rule result-type: a derive macro gives a `syn::Error` to the compiler
fn parse_table_name(input: &DeriveInput) -> Result<String> {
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
                    return Err(Error::new_spanned(value, "table name must not be empty"));
                }
                table = Some(name);
                return Ok(());
            }
            Err(meta.error("unknown model attribute; expected `table = \"...\"`"))
        })?;
    }
    Ok(table.unwrap_or_else(|| to_snake_case(&input.ident.to_string())))
}

// ian-lint-ignore --rule result-type: a derive macro gives a `syn::Error` to the compiler
fn parse_field<'a>(field: &'a Field, ident: &'a Ident) -> Result<ModelField<'a>> {
    let mut column: Option<String> = None;
    let mut generated = false;
    let mut json = false;
    let mut pk = false;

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
                    return Err(Error::new_spanned(value, "column name must not be empty"));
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
        generated,
        json,
        pk,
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
