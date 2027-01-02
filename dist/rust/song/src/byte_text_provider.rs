fn r#__sdf_fn_13(r#__sdf_p_11: __SdfBytes, r#__sdf_p_12: ::core::primitive::u64) -> ::core::result::Result<::std::string::String, r#__SdfType7> {
    let __sdf_utf8_byte_count = r#__sdf_p_11.len() as u64;
    if (__sdf_utf8_byte_count > r#__sdf_p_12) {
    return ::core::result::Result::<::std::string::String, r#__SdfType7>::Err(r#__SdfType7::SdfVariant5(r#__SdfType2{r#__sdf_field_0: __sdf_utf8_byte_count, r#__sdf_field_1: r#__sdf_p_12}));
    }
    match ::std::str::from_utf8(&r#__sdf_p_11) {
        Ok(text) => {
    return ::core::result::Result::<::std::string::String, r#__SdfType7>::Ok(text.to_owned());
        }
        Err(error) => {
    return ::core::result::Result::<::std::string::String, r#__SdfType7>::Err(r#__SdfType7::SdfVariant6(r#__SdfType4{r#__sdf_field_3: error.valid_up_to() as u64}));
        }
    }
  }
fn r#__sdf_fn_16(r#__sdf_p_14: ::std::string::String, r#__sdf_p_15: ::core::primitive::u64) -> ::core::result::Result<__SdfBytes, r#__SdfType7> {
    let __sdf_utf8_byte_count = r#__sdf_p_14.len() as u64;
    if (__sdf_utf8_byte_count > r#__sdf_p_15) {
    return ::core::result::Result::<__SdfBytes, r#__SdfType7>::Err(r#__SdfType7::SdfVariant5(r#__SdfType2{r#__sdf_field_0: __sdf_utf8_byte_count, r#__sdf_field_1: r#__sdf_p_15}));
    }
    return ::core::result::Result::<__SdfBytes, r#__SdfType7>::Ok(__sdf_bytes_from_vec(r#__sdf_p_14.into_bytes()));
  }
