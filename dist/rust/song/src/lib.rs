extern crate r#chirp_retained_bytes;
extern crate r#provenance;
#[allow(non_snake_case, non_camel_case_types)]
mod __sdf_model {
#![allow(unused_parens)]


#[derive(Clone, Copy)]
struct r#__SdfType2 {
r#__sdf_field_0: ::core::primitive::u64,
r#__sdf_field_1: ::core::primitive::u64,
}
#[derive(Clone, Copy)]
struct r#__SdfType4 {
r#__sdf_field_3: ::core::primitive::u64,
}
#[allow(dead_code)]
#[derive(Clone, Copy)]
enum r#__SdfType7 {
SdfVariant5(r#__SdfType2),
SdfVariant6(r#__SdfType4),
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_311 {
pub r#name: ::std::string::String,
pub r#value: ::std::string::String,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#MessageArg(__sdf_record_fields_311);
impl ::core::ops::Deref for r#MessageArg { type Target = __sdf_record_fields_311; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#MessageArg {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (::std::string::String,::std::string::String,) { (self.0.r#name,self.0.r#value,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (::std::string::String,::std::string::String,)) -> Self { Self(__sdf_record_fields_311 { r#name: fields.0,r#value: fields.1, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&::std::string::String,&::std::string::String,) { (&self.0.r#name,&self.0.r#value,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_314 {
pub r#fallback: ::std::string::String,
pub r#key: ::core::option::Option<::std::string::String>,
pub r#arguments: ::std::vec::Vec<r#MessageArg>,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#Message(__sdf_record_fields_314);
impl ::core::ops::Deref for r#Message { type Target = __sdf_record_fields_314; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#Message {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (::std::string::String,::core::option::Option<::std::string::String>,::std::vec::Vec<r#MessageArg>,) { (self.0.r#fallback,self.0.r#key,self.0.r#arguments,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (::std::string::String,::core::option::Option<::std::string::String>,::std::vec::Vec<r#MessageArg>,)) -> Self { Self(__sdf_record_fields_314 { r#fallback: fields.0,r#key: fields.1,r#arguments: fields.2, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&::std::string::String,&::core::option::Option<::std::string::String>,&::std::vec::Vec<r#MessageArg>,) { (&self.0.r#fallback,&self.0.r#key,&self.0.r#arguments,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_318 {
pub r#location: r#__SdfType669,
pub r#message: ::core::option::Option<r#Message>,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#Label(__sdf_record_fields_318);
impl ::core::ops::Deref for r#Label { type Target = __sdf_record_fields_318; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#Label {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (r#__SdfType669,::core::option::Option<r#Message>,) { (self.0.r#location,self.0.r#message,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (r#__SdfType669,::core::option::Option<r#Message>,)) -> Self { Self(__sdf_record_fields_318 { r#location: fields.0,r#message: fields.1, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&r#__SdfType669,&::core::option::Option<r#Message>,) { (&self.0.r#location,&self.0.r#message,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_321 {
pub r#location: r#__SdfType669,
pub r#replacement: ::std::string::String,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#TextEdit(__sdf_record_fields_321);
impl ::core::ops::Deref for r#TextEdit { type Target = __sdf_record_fields_321; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#TextEdit {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (r#__SdfType669,::std::string::String,) { (self.0.r#location,self.0.r#replacement,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (r#__SdfType669,::std::string::String,)) -> Self { Self(__sdf_record_fields_321 { r#location: fields.0,r#replacement: fields.1, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&r#__SdfType669,&::std::string::String,) { (&self.0.r#location,&self.0.r#replacement,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_324 {
pub r#message: r#Message,
pub r#edits: ::std::vec::Vec<r#TextEdit>,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#SuggestedFix(__sdf_record_fields_324);
impl ::core::ops::Deref for r#SuggestedFix { type Target = __sdf_record_fields_324; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#SuggestedFix {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (r#Message,::std::vec::Vec<r#TextEdit>,) { (self.0.r#message,self.0.r#edits,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (r#Message,::std::vec::Vec<r#TextEdit>,)) -> Self { Self(__sdf_record_fields_324 { r#message: fields.0,r#edits: fields.1, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&r#Message,&::std::vec::Vec<r#TextEdit>,) { (&self.0.r#message,&self.0.r#edits,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_327 {
pub r#severity: ::std::string::String,
pub r#code: ::core::option::Option<::std::string::String>,
pub r#message: r#Message,
pub r#primary: ::core::option::Option<r#__SdfType669>,
pub r#labels: ::std::vec::Vec<r#Label>,
pub r#notes: ::std::vec::Vec<r#Message>,
pub r#fixes: ::std::vec::Vec<r#SuggestedFix>,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#Diagnostic(__sdf_record_fields_327);
impl ::core::ops::Deref for r#Diagnostic { type Target = __sdf_record_fields_327; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#Diagnostic {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (::std::string::String,::core::option::Option<::std::string::String>,r#Message,::core::option::Option<r#__SdfType669>,::std::vec::Vec<r#Label>,::std::vec::Vec<r#Message>,::std::vec::Vec<r#SuggestedFix>,) { (self.0.r#severity,self.0.r#code,self.0.r#message,self.0.r#primary,self.0.r#labels,self.0.r#notes,self.0.r#fixes,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (::std::string::String,::core::option::Option<::std::string::String>,r#Message,::core::option::Option<r#__SdfType669>,::std::vec::Vec<r#Label>,::std::vec::Vec<r#Message>,::std::vec::Vec<r#SuggestedFix>,)) -> Self { Self(__sdf_record_fields_327 { r#severity: fields.0,r#code: fields.1,r#message: fields.2,r#primary: fields.3,r#labels: fields.4,r#notes: fields.5,r#fixes: fields.6, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&::std::string::String,&::core::option::Option<::std::string::String>,&r#Message,&::core::option::Option<r#__SdfType669>,&::std::vec::Vec<r#Label>,&::std::vec::Vec<r#Message>,&::std::vec::Vec<r#SuggestedFix>,) { (&self.0.r#severity,&self.0.r#code,&self.0.r#message,&self.0.r#primary,&self.0.r#labels,&self.0.r#notes,&self.0.r#fixes,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_335 {
pub r#diagnostics: ::std::vec::Vec<r#Diagnostic>,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#DiagnosticSet(__sdf_record_fields_335);
impl ::core::ops::Deref for r#DiagnosticSet { type Target = __sdf_record_fields_335; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#DiagnosticSet {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (::std::vec::Vec<r#Diagnostic>,) { (self.0.r#diagnostics,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (::std::vec::Vec<r#Diagnostic>,)) -> Self { Self(__sdf_record_fields_335 { r#diagnostics: fields.0, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&::std::vec::Vec<r#Diagnostic>,) { (&self.0.r#diagnostics,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_337 {
pub r#source: ::std::string::String,
pub r#input: __SdfBytes,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#SourceSnapshot(__sdf_record_fields_337);
impl ::core::ops::Deref for r#SourceSnapshot { type Target = __sdf_record_fields_337; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#SourceSnapshot {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (::std::string::String,__SdfBytes,) { (self.0.r#source,self.0.r#input,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (::std::string::String,__SdfBytes,)) -> Self { Self(__sdf_record_fields_337 { r#source: fields.0,r#input: fields.1, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&::std::string::String,&__SdfBytes,) { (&self.0.r#source,&self.0.r#input,) }
}
#[derive(Clone)]
struct r#__SdfType340 {
r#__sdf_field_341: r#__SdfType669,
r#__sdf_field_342: ::core::option::Option<r#__SdfType669>,
}
#[cfg(not(panic = "unwind"))] compile_error!("Rust profile requires panic=unwind");

fn __sdf_f32(value: f32) -> f32 {
    if value.is_nan() { f32::from_bits(0x7fc00000) } else { value }
}
fn __sdf_f64(value: f64) -> f64 {
    if value.is_nan() { f64::from_bits(0x7ff8000000000000) } else { value }
}
fn __sdf_float_negative(value: f64) -> bool { !value.is_nan() && value.is_sign_negative() }
fn __sdf_float_to_integer(value: f64, lower: f64, upper: f64) -> f64 {
    let truncated = value.trunc();
    assert!(truncated >= lower && truncated < upper, "floating conversion out of range");
    truncated
}

pub use ::chirp_retained_bytes::RetainedBytes as __SdfBytes;
fn __sdf_bytes_from_vec(value: Vec<u8>) -> __SdfBytes {
    __SdfBytes::from_vec(value)
}
fn __sdf_bytes_from_array<const N: usize>(value: [u8; N]) -> __SdfBytes {
    __sdf_bytes_from_vec(Vec::from(value))
}
fn __sdf_bytes_into_vec(value: __SdfBytes) -> Vec<u8> { value.into_vec() }
fn __sdf_bytes_slice(value: __SdfBytes, offset: u64, length: u64) -> __SdfBytes {
    value.slice(offset, length)
}pub struct SdfOwner<T> {
    value: Option<T>,
    release: fn(T),
}
impl<T> ::core::fmt::Debug for SdfOwner<T> {
    fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        formatter.write_str("SdfOwner")
    }
}
impl<T> SdfOwner<T> {
    pub fn new(value: T, release: fn(T)) -> Self { Self { value: Some(value), release } }
    #[allow(dead_code)]
    pub fn take(mut self) -> T { self.value.take().expect("SDF moved owner") }
}
impl<T> Drop for SdfOwner<T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() { (self.release)(value); }
    }
}
impl<T> ::std::ops::Deref for SdfOwner<T> {
    type Target = T;
    fn deref(&self) -> &T { self.value.as_ref().expect("SDF moved owner") }
}
impl<T> ::std::ops::DerefMut for SdfOwner<T> {
    fn deref_mut(&mut self) -> &mut T { self.value.as_mut().expect("SDF moved owner") }
}
impl SdfOwner<Vec<u8>> {
    #[allow(dead_code)]
    pub fn from_vec(value: Vec<u8>) -> Self { Self::with_release(value, drop) }
    pub fn with_release(value: Vec<u8>, release: fn(Vec<u8>)) -> Self { Self::new(value, release) }
    #[allow(dead_code)]
    pub fn into_vec(self) -> Vec<u8> { self.take() }
    pub fn allocate(length: u64, limit: u64) -> Self {
        assert!(length <= limit, "byte allocation limit exceeded");
        let length = usize::try_from(length).expect("byte allocation size");
        let mut storage = Vec::new();
        storage.try_reserve_exact(length).expect("byte allocation");
        storage.resize(length, 0);
        Self::from_vec(storage)
    }
}
#[allow(dead_code)]
pub type ByteStorageOwner = SdfOwner<Vec<u8>>;

#[allow(dead_code)]
pub struct SdfResourceOwner<T> {
    cell: ::std::rc::Rc<::std::cell::RefCell<Option<T>>>,
    release: fn(T),
}
impl<T> ::core::fmt::Debug for SdfResourceOwner<T> {
    fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        formatter.write_str("SdfOwner")
    }
}
#[allow(dead_code)]
impl<T> SdfResourceOwner<T> {
    pub fn new(value: T, release: fn(T)) -> Self {
        Self { cell: ::std::rc::Rc::new(::std::cell::RefCell::new(Some(value))), release }
    }
    pub fn take(self) -> T {
        let value = self.cell.borrow_mut().take().expect("SDF moved owner");
        value
    }
    pub fn view(&self, exclusive: bool) -> SdfResourceView<'static, T> {
        SdfResourceView { cell: self.cell.clone(), exclusive, lifetime: ::core::marker::PhantomData }
    }
}
impl<T> Drop for SdfResourceOwner<T> {
    fn drop(&mut self) {
        let value = self.cell.borrow_mut().take();
        if let Some(value) = value { (self.release)(value); }
    }
}
#[allow(dead_code)]
pub struct SdfResourceView<'a, T> {
    cell: ::std::rc::Rc<::std::cell::RefCell<Option<T>>>,
    exclusive: bool,
    lifetime: ::core::marker::PhantomData<&'a ()>,
}
impl<T> Clone for SdfResourceView<'_, T> {
    fn clone(&self) -> Self {
        Self { cell: self.cell.clone(), exclusive: self.exclusive, lifetime: self.lifetime }
    }
}
#[allow(dead_code)]
impl<T> SdfResourceView<'_, T> {
    pub fn view(&self, exclusive: bool) -> Self {
        assert!(!exclusive || self.exclusive, "SDF shared loan");
        let mut view = self.clone();
        view.exclusive = exclusive;
        view
    }
    pub fn with_shared<R>(&self, body: impl FnOnce(&T) -> R) -> R {
        let value = self.cell.borrow();
        body(value.as_ref().expect("SDF moved owner"))
    }
    pub fn with_exclusive<R>(&self, body: impl FnOnce(&mut T) -> R) -> R {
        assert!(self.exclusive, "SDF shared loan");
        let mut value = self.cell.borrow_mut();
        body(value.as_mut().expect("SDF moved owner"))
    }
}use self::SdfOwner as __SdfOwner;
fn __sdf_bytes_range(total: usize, offset: u64, length: u64) -> ::std::ops::Range<usize> {
    let offset = usize::try_from(offset).expect("byte slice out of range");
    let length = usize::try_from(length).expect("byte slice out of range");
    assert!(offset <= total && length <= total - offset, "byte slice out of range");
    offset..offset + length
}
#[allow(dead_code)]
fn __sdf_bytes_len(value: __SdfBytes) -> u64 { value.len() as u64 }
#[allow(dead_code)]
fn __sdf_bytes_read(value: __SdfBytes, index: u64) -> u8 {
    value[usize::try_from(index).expect("byte index out of range")]
}
#[allow(dead_code)]
fn __sdf_bytes_concat(left: __SdfBytes, right: __SdfBytes) -> __SdfBytes {
    __sdf_bytes_concat_buffer(left, &right)
}
#[allow(dead_code)]
fn __sdf_bytes_concat_buffer(left: __SdfBytes, right: &[u8]) -> __SdfBytes {
    let mut value = Vec::with_capacity((&*left).len().checked_add(right.len()).expect("byte length overflow"));
    value.extend_from_slice(&left);
    value.extend_from_slice(right);
    __sdf_bytes_from_vec(value)
}
#[allow(dead_code)]
fn __sdf_bytes_copy(value: __SdfBytes) -> __SdfBytes { __sdf_bytes_from_vec(value.to_vec()) }
#[allow(dead_code)]
fn __sdf_bytes_equal(left: __SdfBytes, right: __SdfBytes) -> bool { *left == *right }
#[allow(dead_code)]
fn __sdf_bytes_allocate(length: u64) -> __SdfOwner<Vec<u8>> {
    __SdfOwner::allocate(length, __SDF_MAX_SEQUENCE_BYTES)
}
#[allow(dead_code)]
fn __sdf_bytes_buffer_len(value: &[u8]) -> u64 { value.len() as u64 }
#[allow(dead_code)]
fn __sdf_bytes_buffer_read(index: u64, value: &[u8]) -> u8 {
    value[usize::try_from(index).expect("byte index out of range")]
}
#[allow(dead_code)]
fn __sdf_bytes_subrange(offset: u64, length: u64, parent: ::std::ops::Range<usize>) -> ::std::ops::Range<usize> {
    let range = __sdf_bytes_range(parent.len(), offset, length);
    parent.start + range.start..parent.start + range.end
}
#[allow(dead_code)]
enum __SdfByteLoan<'a> { Shared(&'a [u8]), Exclusive(&'a mut [u8]) }
#[allow(dead_code)]
impl<'a> __SdfByteLoan<'a> {
    fn shared(self) -> &'a [u8] {
        match self { Self::Shared(view) => view, Self::Exclusive(view) => view }
    }
    fn exclusive(self) -> &'a mut [u8] {
        match self { Self::Exclusive(view) => view, Self::Shared(_) => unreachable!("shared byte loan") }
    }
}
#[allow(dead_code)]
fn __sdf_bytes_loans<const N: usize>(
    requests: [(::std::ops::Range<usize>, bool); N], mut rest: &mut [u8],
) -> [__SdfByteLoan<'_>; N] {
    let mut order: [usize; N] = ::std::array::from_fn(|i| i);
    order.sort_unstable_by_key(|&i| (requests[i].0.len() != 0, requests[i].0.start, requests[i].0.end));
    let mut views: [Option<__SdfByteLoan<'_>>; N] = ::std::array::from_fn(|_| None);
    let mut consumed = 0;
    let mut cursor = 0;
    while cursor < N {
        let first = cursor;
        let i = order[cursor];
        let (range, exclusive) = &requests[i];
        cursor += 1;
        if range.is_empty() {
            views[i] = Some(if *exclusive { __SdfByteLoan::Exclusive(&mut []) } else { __SdfByteLoan::Shared(&[]) });
            continue;
        }
        let start = range.start;
        let mut end = range.end;
        while cursor < N && requests[order[cursor]].0.start < end {
            let (next, writable) = &requests[order[cursor]];
            assert!(!exclusive && !writable, "overlapping native byte loans");
            end = end.max(next.end);
            cursor += 1;
        }
        let (_, tail) = rest.split_at_mut(start - consumed);
        let (region, tail) = tail.split_at_mut(end - start);
        rest = tail;
        consumed = end;
        if *exclusive {
            views[i] = Some(__SdfByteLoan::Exclusive(region));
        } else {
            let shared: &[u8] = region;
            for &j in &order[first..cursor] {
                let r = &requests[j].0;
                views[j] = Some(__SdfByteLoan::Shared(&shared[r.start - start..r.end - start]));
            }
        }
    }
    views.map(Option::unwrap)
}
#[allow(dead_code)]
fn __sdf_bytes_buffer_write(value: &mut [u8], index: u64, byte: u8) {
    value[usize::try_from(index).expect("byte index out of range")] = byte;
}

fn __sdf_maybe_equal<T>(left: ::core::option::Option<T>, right: ::core::option::Option<T>, same: impl FnOnce(T,T) -> bool) -> bool {
    match (left, right) {
        (::core::option::Option::Some(a), ::core::option::Option::Some(b)) => same(a,b),
        (::core::option::Option::None, ::core::option::Option::None) => true,
        _ => false,
    }
}
#[allow(dead_code)]
pub enum __SdfOutput<'a, T> {
    Slot(&'a mut Option<T>),
    Value(&'a mut T),
    #[doc(hidden)]
    Physical(&'a mut Option<T>, &'a dyn Fn() -> u64, &'a dyn Fn(u64), &'a dyn Fn(&T)),#[cfg(any())]
    #[doc(hidden)]
    Staged(&'a mut Option<T>, __SdfInitPosition<'a>),
}

#[allow(dead_code)]
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct __SdfInitPosition<'a> {
    order: &'a [::std::cell::Cell<usize>],
    index: usize,
    stamp: Option<(&'a ::std::cell::Cell<u64>, &'a ::std::cell::Cell<u64>)>,
}

#[allow(dead_code)]
fn __sdf_install_staged<T>(slot: &mut Option<T>, position: __SdfInitPosition<'_>, value: T) {
    let reserved = position.stamp.map(|(clock, stamp)| {
        let next = clock.get();
        clock.set(next.checked_add(1).expect("SDF object cleanup action order exhausted"));
        (stamp, next)
    });
    let previous = slot.take();
    drop(previous);
    *slot = Some(value);
    if let Some((stamp, next)) = reserved { stamp.set(next); }
    let at = position.order.iter().position(|slot| slot.get() == position.index)
        .expect("checked initialization slot");
    for i in at..position.order.len() - 1 { position.order[i].set(position.order[i + 1].get()); }
    position.order.last().expect("checked initialization scope").set(position.index);
}
impl<'a, T> From<&'a mut Option<T>> for __SdfOutput<'a, T> {
    fn from(slot: &'a mut Option<T>) -> Self { Self::Slot(slot) }
}
#[allow(dead_code)]
fn __sdf_install_physical<T>(
    slot: &mut Option<T>, reserve: &dyn Fn() -> u64, install: &dyn Fn(u64), validate: &dyn Fn(&T), value: T
) {
    validate(&value);
    let stamp = reserve();
    let previous = slot.replace(value);
    install(stamp);
    drop(previous);
}
#[allow(dead_code)]
impl<'a, T> __SdfOutput<'a, T> {
    pub fn slot(slot: &'a mut Option<T>) -> Self { Self::Slot(slot) }
    pub fn value(value: &'a mut T) -> Self { Self::Value(value) }
    pub fn with_native_slot<R>(self, call: impl FnOnce(&mut Option<T>) -> R) -> R {
        match self {
            Self::Slot(slot) => call(slot),
            Self::Physical(slot, reserve, install, validate) => {
                let mut pending = None;
                let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| call(&mut pending)));
                if let Some(value) = pending { __sdf_install_physical(slot, reserve, install, validate, value); }
                match result { Ok(value) => value, Err(panic) => ::std::panic::resume_unwind(panic) }
            }#[cfg(any())]
            Self::Staged(slot, position) => {
                let mut pending = None;
                let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| call(&mut pending)));
                if let Some(value) = pending { __sdf_install_staged(slot, position, value); }
                match result { Ok(value) => value, Err(panic) => ::std::panic::resume_unwind(panic) }
            }
            Self::Value(target) => {
                let mut slot = None;
                let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| call(&mut slot)));
                if let Some(value) = slot { *target = value; }
                match result { Ok(value) => value, Err(panic) => ::std::panic::resume_unwind(panic) }
            }
        }
    }
    pub fn with_projected_native_slot<U, R>(
        mut self, into_value: impl FnOnce(U) -> T, call: impl FnOnce(&mut Option<U>) -> R,
    ) -> R {
        let mut pending = None;
        let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| call(&mut pending)));
        if let Some(value) = pending { self.write(into_value(value)); }
        match result { Ok(value) => value, Err(panic) => ::std::panic::resume_unwind(panic) }
    }
    pub fn reborrow(&mut self) -> __SdfOutput<'_, T> {
        match self {
            Self::Slot(slot) => __SdfOutput::Slot(slot),
            Self::Value(value) => __SdfOutput::Value(value),
            Self::Physical(slot, reserve, install, validate) => __SdfOutput::Physical(slot, *reserve, *install, *validate),#[cfg(any())]
            Self::Staged(slot, position) => __SdfOutput::Staged(slot, *position),
        }
    }
    pub fn as_ref(&self) -> &T {
        self.get().expect("uninitialized output")
    }
    pub fn get(&self) -> Option<&T> {
        match self {
            Self::Slot(slot) | Self::Physical(slot, ..) => slot.as_ref(),#[cfg(any())]
            Self::Staged(slot, ..) => slot.as_ref(),
            Self::Value(value) => Some(value),
        }
    }
    pub fn as_mut(&mut self) -> &mut T {
        match self {
            Self::Slot(slot) | Self::Physical(slot, ..) => slot.as_mut().expect("uninitialized output"),#[cfg(any())]
            Self::Staged(slot, ..) => slot.as_mut().expect("uninitialized output"),
            Self::Value(value) => value,
        }
    }
    pub fn into_initialized(self) -> &'a mut T {
        match self {
            Self::Slot(slot) | Self::Physical(slot, ..) => slot.as_mut().expect("uninitialized output"),
            Self::Value(value) => value,#[cfg(any())]
            Self::Staged(slot, ..) => slot.as_mut().expect("uninitialized output"),
        }
    }
    pub fn write(&mut self, value: T) {
        match self {
            Self::Slot(slot) => **slot = Some(value),
            Self::Value(target) => **target = value,
            Self::Physical(slot, reserve, install, validate) => __sdf_install_physical(slot, *reserve, *install, *validate, value),#[cfg(any())]
            Self::Staged(slot, position) => __sdf_install_staged(slot, *position, value),
        }
    }
}
#[allow(dead_code)]
pub type OutputSlot<'a, T> = __SdfOutput<'a, T>;
fn __sdf_outcome_equal<T, E>(left: Result<T, E>, right: Result<T, E>,
    same_success: impl FnOnce(T,T) -> bool, same_failure: impl FnOnce(E,E) -> bool) -> bool {
    match (left, right) {
        (Ok(a), Ok(b)) => same_success(a,b),
        (Err(a), Err(b)) => same_failure(a,b),
        _ => false,
    }
}



const __SDF_MAX_SEQUENCE_ELEMENTS: u64 = 18446744073709551615u64;
const __SDF_MAX_SEQUENCE_BYTES: u64 = 18446744073709551615u64;
pub struct __SdfSequence<T> {
    items: ::std::sync::Arc<Vec<T>>,
    #[allow(dead_code)]
    snapshot: bool,
}
impl<T> Clone for __SdfSequence<T> {
    fn clone(&self) -> Self {
        Self { items: self.items.clone(), snapshot: true }
    }
}
impl<T> ::std::ops::Deref for __SdfSequence<T> {
    type Target = [T];
    fn deref(&self) -> &[T] { self.items.as_slice() }
}
impl<T> AsRef<[T]> for __SdfSequence<T> {
    fn as_ref(&self) -> &[T] { self.items.as_slice() }
}
impl<T: Clone> __SdfMutableSequence<T> for __SdfSequence<T> {
    fn projection_slice_mut(&mut self) -> &mut [T] {
        ::std::sync::Arc::make_mut(&mut self.items).as_mut_slice()
    }
}
fn __sdf_seq_from_vec<T>(items: Vec<T>) -> __SdfSequence<T> {
    __SdfSequence { items: ::std::sync::Arc::new(items), snapshot: false }
}
fn __sdf_seq_from_array<T, const N: usize>(items: [T; N]) -> __SdfSequence<T> {
    __sdf_seq_from_vec(Vec::from(items))
}
fn __sdf_seq_into_vec<T: Clone>(value: __SdfSequence<T>) -> Vec<T> {
    // A semantic Read still copies its payload even if the original has since dropped.
    if value.snapshot { return value.items.as_ref().clone(); }
    match ::std::sync::Arc::try_unwrap(value.items) {
        Ok(items) => items,
        Err(shared) => shared.as_ref().clone(),
    }
}trait __SdfMutableSequence<T> {
    fn projection_slice_mut(&mut self) -> &mut [T];
}
impl<T> __SdfMutableSequence<T> for Vec<T> {
    fn projection_slice_mut(&mut self) -> &mut [T] { self.as_mut_slice() }
}
fn __sdf_projection_slice_mut<T>(value: &mut impl __SdfMutableSequence<T>) -> &mut [T] {
    value.projection_slice_mut()
}
fn __sdf_seq_len<T>(items: impl AsRef<[T]>) -> u64 { items.as_ref().len() as u64 }
fn __sdf_seq_take_optional<T>(items: Vec<T>, index: u64) -> Option<T> {
    usize::try_from(index).ok().and_then(|i| items.into_iter().nth(i))
}
fn __sdf_seq_take<T>(items: Vec<T>, index: u64) -> T {
    __sdf_seq_take_optional(items, index).expect("SDF bounds")
}
fn __sdf_seq_read<T: Clone>(items: impl AsRef<[T]>, index: u64) -> T {
    __sdf_seq_optional(items, index).expect("SDF bounds")
}
fn __sdf_seq_optional<T: Clone>(items: impl AsRef<[T]>, index: u64) -> ::std::option::Option<T> {
    usize::try_from(index).ok().and_then(|i| items.as_ref().get(i)).cloned()
}
fn __sdf_seq_or_else<T: Clone>(items: impl AsRef<[T]>, index: u64, otherwise: impl FnOnce() -> T) -> T {
    __sdf_seq_optional(items, index).unwrap_or_else(otherwise)
}
// An abandoned affine generator releases its completed prefix in reverse order.
#[allow(dead_code)]
struct __SdfSequenceBuild<T>(Vec<T>);
#[allow(dead_code)]
impl<T> __SdfSequenceBuild<T> {
    fn push(&mut self, value: T) { self.0.push(value); }
    fn finish(mut self) -> Vec<T> { ::core::mem::take(&mut self.0) }
}
impl<T> Drop for __SdfSequenceBuild<T> {
    fn drop(&mut self) {
        while let Some(value) = self.0.pop() { drop(value); }
    }
}
fn __sdf_sequence_storage<T>(count: u64) -> (u64, Vec<T>) {
    assert!(count <= __SDF_MAX_SEQUENCE_ELEMENTS, "SDF sequence element limit");
    let count = usize::try_from(count).expect("SDF sequence count");
    let requested = count.checked_mul(::std::mem::size_of::<T>()).expect("SDF sequence allocation");
    assert!(u64::try_from(requested).is_ok_and(|bytes| bytes <= __SDF_MAX_SEQUENCE_BYTES), "SDF allocation limit");
    let mut items = Vec::new();
    items.try_reserve_exact(count).expect("SDF sequence allocation");
    (count as u64, items)
}
fn __sdf_seq_generate<T>(count: u64, mut element: impl FnMut(u64) -> T) -> __SdfSequence<T> {
    let (count, mut items) = __sdf_sequence_storage(count);
    for index in 0..count { items.push(element(index)); }
    __sdf_seq_from_vec(items)
}
fn __sdf_seq_equal<T: Clone>(left: impl AsRef<[T]>, right: impl AsRef<[T]>, mut same: impl FnMut(T, T) -> bool) -> bool {
    let (left, right) = (left.as_ref(), right.as_ref());
    left.len() == right.len() && left.iter().cloned().zip(right.iter().cloned()).all(|(a,b)| same(a,b))
}
#[allow(dead_code)]
struct __SdfRecordInit<'a, T, V> {
    target: &'a mut Option<T>,
    value: Option<V>,
    initialize: fn(T, V) -> T,
}
impl<T, V> Drop for __SdfRecordInit<'_, T, V> {
    fn drop(&mut self) {
        if let Some(replacement) = self.value.take() {
            let record = self.target.take().expect("initialized record slot");
            *self.target = Some((self.initialize)(record, replacement));
        }
    }
}
fn __sdf_projection_index(index: u64, length: usize) -> usize {
    let index = usize::try_from(index).expect("SDF bounds");
    assert!(index < length, "SDF bounds");
    index
}
fn __sdf_project_index<T>(values: &[T], index: u64) -> &T {
    &values[__sdf_projection_index(index, values.len())]
}
fn __sdf_project_index_mut<T>(values: &mut [T], index: u64) -> &mut T {
    let index = __sdf_projection_index(index, values.len());
    &mut values[index]
}
fn __sdf_object_projection_guards<'a, T, const N: usize>(
    slots: [&'a ::core::cell::RefCell<Option<T>>; N],
    requested: [bool; N],
) -> ([usize; N], [Option<::core::cell::Ref<'a, Option<T>>>; N], [Option<::core::cell::RefMut<'a, Option<T>>>; N]) {
    let leaders = ::core::array::from_fn(|index| {
        (0..index).find(|&earlier| ::core::ptr::eq(slots[earlier], slots[index])).unwrap_or(index)
    });
    let mut writable = [false; N];
    for (index, leader) in leaders.iter().copied().enumerate() {
        writable[leader] |= requested[index];
    }
    let shared = ::core::array::from_fn(|index| {
        (leaders[index] == index && !writable[index]).then(|| slots[index].borrow())
    });
    let exclusive = ::core::array::from_fn(|index| {
        (leaders[index] == index && writable[index]).then(|| slots[index].borrow_mut())
    });
    (leaders, shared, exclusive)
}
fn __sdf_projection_indices<const N: usize>(requests: [(bool, u64); N], length: usize) -> impl Iterator<Item = (u64, usize)> {
    let mut indices = requests.map(|(active, index)| active.then_some(index));
    indices.sort_unstable();
    let mut previous = None;
    indices.into_iter().flatten()
        .filter(move |index| previous.replace(*index) != Some(*index))
        .map(move |index| (index, __sdf_projection_index(index, length)))
}
fn __sdf_projection_select<T, const N: usize>(values: &[T], requests: [(bool, u64); N]) -> impl Iterator<Item = (u64, &T)> {
    __sdf_projection_indices(requests, values.len()).map(move |(key, index)| (key, &values[index]))
}
fn __sdf_projection_select_mut<T, const N: usize>(mut values: &mut [T], requests: [(bool, u64); N]) -> impl Iterator<Item = (u64, &mut T)> {
    let mut offset = 0;
    __sdf_projection_indices(requests, values.len()).map(move |(key, index)| {
        let (_, tail) = ::core::mem::take(&mut values).split_at_mut(index - offset);
        let (entry, rest) = tail.split_first_mut().expect("projected index out of range");
        values = rest;
        offset = index + 1;
        (key, entry)
    })
}

fn r#__sdf_nominal_equal_2(r#sdf_left: r#__SdfType2, r#sdf_right: r#__SdfType2) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).r#__sdf_field_0)) == ::core::clone::Clone::clone(&((r#sdf_right).r#__sdf_field_0))) && (::core::clone::Clone::clone(&((r#sdf_left).r#__sdf_field_1)) == ::core::clone::Clone::clone(&((r#sdf_right).r#__sdf_field_1)));
  }
fn r#__sdf_nominal_equal_4(r#sdf_left: r#__SdfType4, r#sdf_right: r#__SdfType4) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).r#__sdf_field_3)) == ::core::clone::Clone::clone(&((r#sdf_right).r#__sdf_field_3)));
  }
fn r#__sdf_nominal_equal_7(r#sdf_left: r#__SdfType7, r#sdf_right: r#__SdfType7) -> ::core::primitive::bool {
    match (&(r#sdf_left), &(r#sdf_right)) {
(r#__SdfType7::SdfVariant5(sdf_a), r#__SdfType7::SdfVariant5(sdf_b)) => __sdf_nominal_equal_2(sdf_a.clone(), sdf_b.clone()),
(r#__SdfType7::SdfVariant6(sdf_a), r#__SdfType7::SdfVariant6(sdf_b)) => __sdf_nominal_equal_4(sdf_a.clone(), sdf_b.clone()),
_ => false,
}
  }
fn r#__sdf_nominal_equal_311(r#sdf_left: r#MessageArg, r#sdf_right: r#MessageArg) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).0.r#name)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#name))) && (::core::clone::Clone::clone(&((r#sdf_left).0.r#value)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#value)));
  }
fn r#__sdf_nominal_equal_314(r#sdf_left: r#Message, r#sdf_right: r#Message) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).0.r#fallback)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#fallback))) && __sdf_maybe_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#key)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#key)), |__sdf_a_0, __sdf_b_0| {
(__sdf_a_0 == __sdf_b_0)
}) && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#arguments)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#arguments)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_311(__sdf_a_0, __sdf_b_0)
});
  }
fn r#__sdf_nominal_equal_318(r#sdf_left: r#Label, r#sdf_right: r#Label) -> ::core::primitive::bool {
    return true && __sdf_nominal_equal_669(::core::clone::Clone::clone(&((r#sdf_left).0.r#location)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#location))) && __sdf_maybe_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#message)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#message)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_314(__sdf_a_0, __sdf_b_0)
});
  }
fn r#__sdf_nominal_equal_321(r#sdf_left: r#TextEdit, r#sdf_right: r#TextEdit) -> ::core::primitive::bool {
    return true && __sdf_nominal_equal_669(::core::clone::Clone::clone(&((r#sdf_left).0.r#location)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#location))) && (::core::clone::Clone::clone(&((r#sdf_left).0.r#replacement)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#replacement)));
  }
fn r#__sdf_nominal_equal_324(r#sdf_left: r#SuggestedFix, r#sdf_right: r#SuggestedFix) -> ::core::primitive::bool {
    return true && __sdf_nominal_equal_314(::core::clone::Clone::clone(&((r#sdf_left).0.r#message)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#message))) && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#edits)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#edits)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_321(__sdf_a_0, __sdf_b_0)
});
  }
fn r#__sdf_nominal_equal_327(r#sdf_left: r#Diagnostic, r#sdf_right: r#Diagnostic) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).0.r#severity)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#severity))) && __sdf_maybe_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#code)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#code)), |__sdf_a_0, __sdf_b_0| {
(__sdf_a_0 == __sdf_b_0)
}) && __sdf_nominal_equal_314(::core::clone::Clone::clone(&((r#sdf_left).0.r#message)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#message))) && __sdf_maybe_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#primary)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#primary)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_669(__sdf_a_0, __sdf_b_0)
}) && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#labels)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#labels)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_318(__sdf_a_0, __sdf_b_0)
}) && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#notes)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#notes)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_314(__sdf_a_0, __sdf_b_0)
}) && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#fixes)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#fixes)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_324(__sdf_a_0, __sdf_b_0)
});
  }
fn r#__sdf_nominal_equal_335(r#sdf_left: r#DiagnosticSet, r#sdf_right: r#DiagnosticSet) -> ::core::primitive::bool {
    return true && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#diagnostics)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#diagnostics)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_327(__sdf_a_0, __sdf_b_0)
});
  }
fn r#__sdf_nominal_equal_337(r#sdf_left: r#SourceSnapshot, r#sdf_right: r#SourceSnapshot) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).0.r#source)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#source))) && __sdf_bytes_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#input)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#input)));
  }
fn r#__sdf_nominal_equal_340(r#sdf_left: r#__SdfType340, r#sdf_right: r#__SdfType340) -> ::core::primitive::bool {
    return true && __sdf_nominal_equal_669(::core::clone::Clone::clone(&((r#sdf_left).r#__sdf_field_341)), ::core::clone::Clone::clone(&((r#sdf_right).r#__sdf_field_341))) && __sdf_maybe_equal(::core::clone::Clone::clone(&((r#sdf_left).r#__sdf_field_342)), ::core::clone::Clone::clone(&((r#sdf_right).r#__sdf_field_342)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_669(__sdf_a_0, __sdf_b_0)
});
  }
fn r#__sdf_nominal_equal_667(r#sdf_left: r#__SdfType667, r#sdf_right: r#__SdfType667) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).r#artifact)) == ::core::clone::Clone::clone(&((r#sdf_right).r#artifact))) && (::core::clone::Clone::clone(&((r#sdf_left).r#revision)) == ::core::clone::Clone::clone(&((r#sdf_right).r#revision))) && (::core::clone::Clone::clone(&((r#sdf_left).r#element)) == ::core::clone::Clone::clone(&((r#sdf_right).r#element)));
  }
fn r#__sdf_nominal_equal_668(r#sdf_left: r#__SdfType668, r#sdf_right: r#__SdfType668) -> ::core::primitive::bool {
    return true && __sdf_nominal_equal_667(::core::clone::Clone::clone(&((r#sdf_left).r#element)), ::core::clone::Clone::clone(&((r#sdf_right).r#element))) && (::core::clone::Clone::clone(&((r#sdf_left).r#kind)) == ::core::clone::Clone::clone(&((r#sdf_right).r#kind))) && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).r#locations)), ::core::clone::Clone::clone(&((r#sdf_right).r#locations)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_669(__sdf_a_0, __sdf_b_0)
}) && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).r#relations)), ::core::clone::Clone::clone(&((r#sdf_right).r#relations)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_671(__sdf_a_0, __sdf_b_0)
});
  }
fn r#__sdf_nominal_equal_669(r#sdf_left: r#__SdfType669, r#sdf_right: r#__SdfType669) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).r#source)) == ::core::clone::Clone::clone(&((r#sdf_right).r#source))) && (::core::clone::Clone::clone(&((r#sdf_left).r#start)) == ::core::clone::Clone::clone(&((r#sdf_right).r#start))) && (::core::clone::Clone::clone(&((r#sdf_left).r#end)) == ::core::clone::Clone::clone(&((r#sdf_right).r#end))) && __sdf_maybe_equal(::core::clone::Clone::clone(&((r#sdf_left).r#text)), ::core::clone::Clone::clone(&((r#sdf_right).r#text)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_672(__sdf_a_0, __sdf_b_0)
}) && __sdf_bytes_equal(::core::clone::Clone::clone(&((r#sdf_left).r#bytes)), ::core::clone::Clone::clone(&((r#sdf_right).r#bytes)));
  }
fn r#__sdf_nominal_equal_670(r#sdf_left: r#__SdfType670, r#sdf_right: r#__SdfType670) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).r#offset)) == ::core::clone::Clone::clone(&((r#sdf_right).r#offset))) && (::core::clone::Clone::clone(&((r#sdf_left).r#line)) == ::core::clone::Clone::clone(&((r#sdf_right).r#line))) && (::core::clone::Clone::clone(&((r#sdf_left).r#column)) == ::core::clone::Clone::clone(&((r#sdf_right).r#column)));
  }
fn r#__sdf_nominal_equal_671(r#sdf_left: r#__SdfType671, r#sdf_right: r#__SdfType671) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).r#role)) == ::core::clone::Clone::clone(&((r#sdf_right).r#role))) && __sdf_nominal_equal_667(::core::clone::Clone::clone(&((r#sdf_left).r#parent)), ::core::clone::Clone::clone(&((r#sdf_right).r#parent)));
  }
fn r#__sdf_nominal_equal_672(r#sdf_left: r#__SdfType672, r#sdf_right: r#__SdfType672) -> ::core::primitive::bool {
    return true && __sdf_nominal_equal_670(::core::clone::Clone::clone(&((r#sdf_left).r#start)), ::core::clone::Clone::clone(&((r#sdf_right).r#start))) && __sdf_nominal_equal_670(::core::clone::Clone::clone(&((r#sdf_left).r#end)), ::core::clone::Clone::clone(&((r#sdf_right).r#end)));
  }


type r#__SdfType669 = ::r#provenance::r#__sdf_loan_record_99;
#[allow(dead_code)]
fn __sdf_into_669(value: ::r#provenance::r#__sdf_loan_record_99) -> r#__SdfType669 { value }
#[allow(dead_code)]
fn __sdf_from_669(value: r#__SdfType669) -> ::r#provenance::r#__sdf_loan_record_99 { value }

type r#__SdfType672 = ::r#provenance::r#__sdf_loan_record_96;
#[allow(dead_code)]
fn __sdf_into_672(value: ::r#provenance::r#__sdf_loan_record_96) -> r#__SdfType672 { value }
#[allow(dead_code)]
fn __sdf_from_672(value: r#__SdfType672) -> ::r#provenance::r#__sdf_loan_record_96 { value }

type r#__SdfType670 = ::r#provenance::r#__sdf_loan_record_92;
#[allow(dead_code)]
fn __sdf_into_670(value: ::r#provenance::r#__sdf_loan_record_92) -> r#__SdfType670 { value }
#[allow(dead_code)]
fn __sdf_from_670(value: r#__SdfType670) -> ::r#provenance::r#__sdf_loan_record_92 { value }

type r#__SdfType667 = ::r#provenance::r#__sdf_loan_record_105;
#[allow(dead_code)]
fn __sdf_into_667(value: ::r#provenance::r#__sdf_loan_record_105) -> r#__SdfType667 { value }
#[allow(dead_code)]
fn __sdf_from_667(value: r#__SdfType667) -> ::r#provenance::r#__sdf_loan_record_105 { value }

type r#__SdfType668 = ::r#provenance::r#__sdf_loan_record_112;
#[allow(dead_code)]
fn __sdf_into_668(value: ::r#provenance::r#__sdf_loan_record_112) -> r#__SdfType668 { value }
#[allow(dead_code)]
fn __sdf_from_668(value: r#__SdfType668) -> ::r#provenance::r#__sdf_loan_record_112 { value }

type r#__SdfType671 = ::r#provenance::r#__sdf_loan_record_109;
#[allow(dead_code)]
fn __sdf_into_671(value: ::r#provenance::r#__sdf_loan_record_109) -> r#__SdfType671 { value }
#[allow(dead_code)]
fn __sdf_from_671(value: r#__SdfType671) -> ::r#provenance::r#__sdf_loan_record_109 { value }



fn r#__sdf_fn_343(r#__sdf_p_18: &::std::string::String, r#__sdf_p_19: &::std::string::String) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_22 = (match &({
r#__sdf_fn_368(&(*r#__sdf_p_18))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_20 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_20))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_21 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_21)))
};
},
});
    let r#__sdf_local_25 = (match &({
r#__sdf_fn_368(&(*r#__sdf_p_19))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_23 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_23))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_24 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_24)))
};
},
});
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Ok(r#__sdf_fn_370(&({
    let r#__sdf_local_379 = ::core::clone::Clone::clone(&(r#__sdf_local_22));
    let r#__sdf_local_380 = ::core::clone::Clone::clone(&(r#__sdf_local_25));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_379), ::core::convert::identity(r#__sdf_local_380)])
})))
};
  }
fn r#__sdf_fn_344(r#__sdf_p_26: &r#__SdfType669, r#__sdf_p_27: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_30 = (match &({
r#__sdf_fn_377(&(*r#__sdf_p_26), &(*r#__sdf_p_27))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_28 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_28))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_29 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_29)))
};
},
});
    let r#__sdf_local_33 = (match &({
    let __sdf_arg_16_0 = {
    let _ = ();
String::from("  --> ")
};
r#__sdf_fn_343(&(__sdf_arg_16_0), &(((r#__sdf_local_30).r#__sdf_field_341).r#source))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_31 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_31))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_32 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_32)))
};
},
});
    let r#__sdf_local_39 = (match &(::core::clone::Clone::clone(&(((r#__sdf_local_30).r#__sdf_field_341).r#text))) {
::core::option::Option::Some(__sdf_payload) => {
    let r#__sdf_local_34 = ::core::clone::Clone::clone(__sdf_payload);
    let r#__sdf_local_35 = ::core::clone::Clone::clone(&((r#__sdf_local_34).r#start));
r#__sdf_fn_370(&({
    let r#__sdf_local_381 = __sdf_bytes_from_array([{
    let _ = ();
58u8
}]);
    let r#__sdf_local_382 = {
r#__sdf_fn_371(&((r#__sdf_local_35).r#line))
};
    let r#__sdf_local_383 = __sdf_bytes_from_array([{
    let _ = ();
58u8
}]);
    let r#__sdf_local_384 = {
r#__sdf_fn_371(&((r#__sdf_local_35).r#column))
};
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_381), ::core::convert::identity(r#__sdf_local_382), ::core::convert::identity(r#__sdf_local_383), ::core::convert::identity(r#__sdf_local_384)])
}))
},
::core::option::Option::None => {
    let r#__sdf_local_38 = (match &(r#__sdf_fn_368(&({
    let _ = ();
String::from(":bytes ")
}))) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_36 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_36))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_37 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_37)))
};
},
});
r#__sdf_fn_370(&({
    let r#__sdf_local_385 = ::core::clone::Clone::clone(&(r#__sdf_local_38));
    let r#__sdf_local_386 = {
r#__sdf_fn_371(&(((r#__sdf_local_30).r#__sdf_field_341).r#start))
};
    let r#__sdf_local_387 = __sdf_bytes_from_array([{
    let _ = ();
46u8
}, {
    let _ = ();
46u8
}]);
    let r#__sdf_local_388 = {
r#__sdf_fn_371(&(((r#__sdf_local_30).r#__sdf_field_341).r#end))
};
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_385), ::core::convert::identity(r#__sdf_local_386), ::core::convert::identity(r#__sdf_local_387), ::core::convert::identity(r#__sdf_local_388)])
}))
},
});
    let r#__sdf_local_41 = (match &(::core::clone::Clone::clone(&((r#__sdf_local_30).r#__sdf_field_342))) {
::core::option::Option::Some(__sdf_payload) => {
    let r#__sdf_local_40 = ::core::clone::Clone::clone(__sdf_payload);
r#__sdf_fn_370(&({
    let r#__sdf_local_389 = __sdf_bytes_from_array([{
    let _ = ();
10u8
}, {
    let _ = ();
32u8
}, {
    let _ = ();
32u8
}, {
    let _ = ();
124u8
}, {
    let _ = ();
32u8
}]);
    let r#__sdf_local_390 = ::core::clone::Clone::clone(&((r#__sdf_local_40).r#bytes));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_389), ::core::convert::identity(r#__sdf_local_390)])
}))
},
::core::option::Option::None => {
__sdf_bytes_from_array([])
},
});
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Ok(r#__sdf_fn_370(&({
    let r#__sdf_local_391 = ::core::clone::Clone::clone(&(r#__sdf_local_33));
    let r#__sdf_local_392 = ::core::clone::Clone::clone(&(r#__sdf_local_39));
    let r#__sdf_local_393 = ::core::clone::Clone::clone(&(r#__sdf_local_41));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_391), ::core::convert::identity(r#__sdf_local_392), ::core::convert::identity(r#__sdf_local_393)])
})))
};
  }
fn r#__sdf_fn_345(r#__sdf_p_42: &r#Diagnostic, r#__sdf_p_43: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_46 = (match &({
r#__sdf_fn_368(&(((*r#__sdf_p_42)).0.r#severity))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_44 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_44))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_45 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_45)))
};
},
});
    let r#__sdf_local_51 = {
    #[allow(unused_mut, unused_assignments)]
    let mut r#__sdf_local_398: ::core::option::Option<__SdfBytes> = ::core::option::Option::None;
    {
    let _ = &(((*r#__sdf_p_42)).0.r#code);
    r#__sdf_local_398 = ::core::option::Option::Some((match &(((*r#__sdf_p_42)).0.r#code) {
::core::option::Option::Some(_) => {
    let r#__sdf_local_50 = (match &({
#[allow(unused_assignments)] let mut __sdf_arg_26_0 = None;
__sdf_arg_26_0 = Some(&((*(((*r#__sdf_p_42)).0.r#code).as_ref().expect("checked Optional payload"))));
r#__sdf_fn_368(__sdf_arg_26_0.expect("prepared projection"))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_48 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_48))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_49 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_49)))
};
},
});
r#__sdf_fn_370(&({
    let r#__sdf_local_394 = __sdf_bytes_from_array([{
    let _ = ();
91u8
}]);
    let r#__sdf_local_395 = ::core::clone::Clone::clone(&(r#__sdf_local_50));
    let r#__sdf_local_396 = __sdf_bytes_from_array([{
    let _ = ();
93u8
}]);
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_394), ::core::convert::identity(r#__sdf_local_395), ::core::convert::identity(r#__sdf_local_396)])
}))
},
::core::option::Option::None => {
__sdf_bytes_from_array([])
},
}));
    }
::core::clone::Clone::clone(&((*r#__sdf_local_398.as_ref().expect("uninitialized value slot"))))
};
    let r#__sdf_local_54 = (match &({
    let __sdf_arg_67_0 = {
    let _ = ();
String::from(": ")
};
r#__sdf_fn_343(&(__sdf_arg_67_0), &((((*r#__sdf_p_42)).0.r#message).0.r#fallback))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_52 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_52))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_53 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_53)))
};
},
});
    #[allow(unused_mut)] let mut r#__sdf_local_55 = r#__sdf_fn_370(&({
    let r#__sdf_local_399 = ::core::clone::Clone::clone(&(r#__sdf_local_46));
    let r#__sdf_local_400 = ::core::clone::Clone::clone(&(r#__sdf_local_51));
    let r#__sdf_local_401 = ::core::clone::Clone::clone(&(r#__sdf_local_54));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_399), ::core::convert::identity(r#__sdf_local_400), ::core::convert::identity(r#__sdf_local_401)])
}));
{
    {
    let _ = &(((*r#__sdf_p_42)).0.r#primary);
(match &(((*r#__sdf_p_42)).0.r#primary) {
::core::option::Option::Some(_) => {
    {
    let r#__sdf_local_59 = (match &({
#[allow(unused_assignments)] let mut __sdf_arg_112_0 = None;
__sdf_arg_112_0 = Some(&((*(((*r#__sdf_p_42)).0.r#primary).as_ref().expect("checked Optional payload"))));
r#__sdf_fn_344(__sdf_arg_112_0.expect("prepared projection"), &(*r#__sdf_p_43))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_57 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_57))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_58 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_58)))
};
},
});
    let _ = {
    let r#__sdf_local_405 = r#__sdf_fn_370(&({
    let r#__sdf_local_402 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_403 = __sdf_bytes_from_array([{
    let _ = ();
10u8
}]);
    let r#__sdf_local_404 = ::core::clone::Clone::clone(&(r#__sdf_local_59));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_402), ::core::convert::identity(r#__sdf_local_403), ::core::convert::identity(r#__sdf_local_404)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_405);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    }
    for __sdf_each_60 in (::core::clone::Clone::clone(&(((*r#__sdf_p_42)).0.r#labels))).iter().cloned() {
    let r#__sdf_local_60 = __sdf_each_60;
    let r#__sdf_local_63 = (match &({
r#__sdf_fn_344(&((r#__sdf_local_60).0.r#location), &(*r#__sdf_p_43))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_61 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_61))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_62 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_62)))
};
},
});
    let _ = {
    let r#__sdf_local_410 = r#__sdf_fn_370(&({
    let r#__sdf_local_407 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_408 = __sdf_bytes_from_array([{
    let _ = ();
10u8
}]);
    let r#__sdf_local_409 = ::core::clone::Clone::clone(&(r#__sdf_local_63));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_407), ::core::convert::identity(r#__sdf_local_408), ::core::convert::identity(r#__sdf_local_409)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_410);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    let _ = (match &(::core::clone::Clone::clone(&((r#__sdf_local_60).0.r#message))) {
::core::option::Option::Some(__sdf_payload) => {
    let r#__sdf_local_64 = ::core::clone::Clone::clone(__sdf_payload);
    {
    let r#__sdf_local_67 = (match &({
    let __sdf_arg_207_0 = {
    let _ = ();
String::from("\u{a}  = ")
};
r#__sdf_fn_343(&(__sdf_arg_207_0), &((r#__sdf_local_64).0.r#fallback))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_65 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_65))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_66 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_66)))
};
},
});
    let _ = {
    let r#__sdf_local_413 = r#__sdf_fn_370(&({
    let r#__sdf_local_411 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_412 = ::core::clone::Clone::clone(&(r#__sdf_local_67));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_411), ::core::convert::identity(r#__sdf_local_412)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_413);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    }
{
    let _ = ();
()
}
},
::core::option::Option::None => {
    {
    }
{
    let _ = ();
()
}
},
});
    }
    for __sdf_each_68 in (::core::clone::Clone::clone(&(((*r#__sdf_p_42)).0.r#notes))).iter().cloned() {
    let r#__sdf_local_68 = __sdf_each_68;
    let r#__sdf_local_71 = (match &({
    let __sdf_arg_263_0 = {
    let _ = ();
String::from("\u{a}  = note: ")
};
r#__sdf_fn_343(&(__sdf_arg_263_0), &((r#__sdf_local_68).0.r#fallback))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_69 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_69))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_70 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_70)))
};
},
});
    let _ = {
    let r#__sdf_local_417 = r#__sdf_fn_370(&({
    let r#__sdf_local_415 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_416 = ::core::clone::Clone::clone(&(r#__sdf_local_71));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_415), ::core::convert::identity(r#__sdf_local_416)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_417);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    }
    for __sdf_each_72 in (::core::clone::Clone::clone(&(((*r#__sdf_p_42)).0.r#fixes))).iter().cloned() {
    let r#__sdf_local_72 = __sdf_each_72;
    let r#__sdf_local_75 = (match &({
    let __sdf_arg_306_0 = {
    let _ = ();
String::from("\u{a}  = help: ")
};
r#__sdf_fn_343(&(__sdf_arg_306_0), &(((r#__sdf_local_72).0.r#message).0.r#fallback))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_73 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_73))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_74 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_74)))
};
},
});
    let _ = {
    let r#__sdf_local_421 = r#__sdf_fn_370(&({
    let r#__sdf_local_419 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_420 = ::core::clone::Clone::clone(&(r#__sdf_local_75));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_419), ::core::convert::identity(r#__sdf_local_420)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_421);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    for __sdf_each_76 in (::core::clone::Clone::clone(&((r#__sdf_local_72).0.r#edits))).iter().cloned() {
    let r#__sdf_local_76 = __sdf_each_76;
    let r#__sdf_local_79 = (match &({
r#__sdf_fn_344(&((r#__sdf_local_76).0.r#location), &(*r#__sdf_p_43))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_77 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_77))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_78 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_78)))
};
},
});
    let r#__sdf_local_82 = (match &({
r#__sdf_fn_373(&((r#__sdf_local_76).0.r#replacement))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_80 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_80))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_81 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_81)))
};
},
});
    let r#__sdf_local_85 = (match &(r#__sdf_fn_368(&({
    let _ = ();
String::from("\u{a}  = replacement: ")
}))) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_83 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_83))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_84 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_84)))
};
},
});
    let _ = {
    let r#__sdf_local_428 = r#__sdf_fn_370(&({
    let r#__sdf_local_423 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_424 = __sdf_bytes_from_array([{
    let _ = ();
10u8
}]);
    let r#__sdf_local_425 = ::core::clone::Clone::clone(&(r#__sdf_local_79));
    let r#__sdf_local_426 = ::core::clone::Clone::clone(&(r#__sdf_local_85));
    let r#__sdf_local_427 = ::core::clone::Clone::clone(&(r#__sdf_local_82));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_423), ::core::convert::identity(r#__sdf_local_424), ::core::convert::identity(r#__sdf_local_425), ::core::convert::identity(r#__sdf_local_426), ::core::convert::identity(r#__sdf_local_427)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_428);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    }
    }
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Ok(::core::clone::Clone::clone(&(r#__sdf_local_55)))
};
},
::core::option::Option::None => {
    {
    }
    for __sdf_each_86 in (::core::clone::Clone::clone(&(((*r#__sdf_p_42)).0.r#labels))).iter().cloned() {
    let r#__sdf_local_86 = __sdf_each_86;
    let r#__sdf_local_89 = (match &({
r#__sdf_fn_344(&((r#__sdf_local_86).0.r#location), &(*r#__sdf_p_43))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_87 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_87))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_88 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_88)))
};
},
});
    let _ = {
    let r#__sdf_local_433 = r#__sdf_fn_370(&({
    let r#__sdf_local_430 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_431 = __sdf_bytes_from_array([{
    let _ = ();
10u8
}]);
    let r#__sdf_local_432 = ::core::clone::Clone::clone(&(r#__sdf_local_89));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_430), ::core::convert::identity(r#__sdf_local_431), ::core::convert::identity(r#__sdf_local_432)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_433);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    let _ = (match &(::core::clone::Clone::clone(&((r#__sdf_local_86).0.r#message))) {
::core::option::Option::Some(__sdf_payload) => {
    let r#__sdf_local_90 = ::core::clone::Clone::clone(__sdf_payload);
    {
    let r#__sdf_local_93 = (match &({
    let __sdf_arg_491_0 = {
    let _ = ();
String::from("\u{a}  = ")
};
r#__sdf_fn_343(&(__sdf_arg_491_0), &((r#__sdf_local_90).0.r#fallback))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_91 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_91))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_92 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_92)))
};
},
});
    let _ = {
    let r#__sdf_local_436 = r#__sdf_fn_370(&({
    let r#__sdf_local_434 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_435 = ::core::clone::Clone::clone(&(r#__sdf_local_93));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_434), ::core::convert::identity(r#__sdf_local_435)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_436);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    }
{
    let _ = ();
()
}
},
::core::option::Option::None => {
    {
    }
{
    let _ = ();
()
}
},
});
    }
    for __sdf_each_94 in (::core::clone::Clone::clone(&(((*r#__sdf_p_42)).0.r#notes))).iter().cloned() {
    let r#__sdf_local_94 = __sdf_each_94;
    let r#__sdf_local_97 = (match &({
    let __sdf_arg_547_0 = {
    let _ = ();
String::from("\u{a}  = note: ")
};
r#__sdf_fn_343(&(__sdf_arg_547_0), &((r#__sdf_local_94).0.r#fallback))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_95 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_95))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_96 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_96)))
};
},
});
    let _ = {
    let r#__sdf_local_440 = r#__sdf_fn_370(&({
    let r#__sdf_local_438 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_439 = ::core::clone::Clone::clone(&(r#__sdf_local_97));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_438), ::core::convert::identity(r#__sdf_local_439)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_440);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    }
    for __sdf_each_98 in (::core::clone::Clone::clone(&(((*r#__sdf_p_42)).0.r#fixes))).iter().cloned() {
    let r#__sdf_local_98 = __sdf_each_98;
    let r#__sdf_local_101 = (match &({
    let __sdf_arg_590_0 = {
    let _ = ();
String::from("\u{a}  = help: ")
};
r#__sdf_fn_343(&(__sdf_arg_590_0), &(((r#__sdf_local_98).0.r#message).0.r#fallback))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_99 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_99))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_100 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_100)))
};
},
});
    let _ = {
    let r#__sdf_local_444 = r#__sdf_fn_370(&({
    let r#__sdf_local_442 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_443 = ::core::clone::Clone::clone(&(r#__sdf_local_101));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_442), ::core::convert::identity(r#__sdf_local_443)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_444);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    for __sdf_each_102 in (::core::clone::Clone::clone(&((r#__sdf_local_98).0.r#edits))).iter().cloned() {
    let r#__sdf_local_102 = __sdf_each_102;
    let r#__sdf_local_105 = (match &({
r#__sdf_fn_344(&((r#__sdf_local_102).0.r#location), &(*r#__sdf_p_43))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_103 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_103))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_104 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_104)))
};
},
});
    let r#__sdf_local_108 = (match &({
r#__sdf_fn_373(&((r#__sdf_local_102).0.r#replacement))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_106 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_106))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_107 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_107)))
};
},
});
    let r#__sdf_local_111 = (match &(r#__sdf_fn_368(&({
    let _ = ();
String::from("\u{a}  = replacement: ")
}))) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_109 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_109))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_110 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_110)))
};
},
});
    let _ = {
    let r#__sdf_local_451 = r#__sdf_fn_370(&({
    let r#__sdf_local_446 = ::core::clone::Clone::clone(&(r#__sdf_local_55));
    let r#__sdf_local_447 = __sdf_bytes_from_array([{
    let _ = ();
10u8
}]);
    let r#__sdf_local_448 = ::core::clone::Clone::clone(&(r#__sdf_local_105));
    let r#__sdf_local_449 = ::core::clone::Clone::clone(&(r#__sdf_local_111));
    let r#__sdf_local_450 = ::core::clone::Clone::clone(&(r#__sdf_local_108));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_446), ::core::convert::identity(r#__sdf_local_447), ::core::convert::identity(r#__sdf_local_448), ::core::convert::identity(r#__sdf_local_449), ::core::convert::identity(r#__sdf_local_450)])
}));
    let _ = ();
    r#__sdf_local_55 = ::core::convert::identity(r#__sdf_local_451);
::core::clone::Clone::clone(&(r#__sdf_local_55))
};
    }
    }
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Ok(::core::clone::Clone::clone(&(r#__sdf_local_55)))
};
},
})
    }
}
  }
fn r#__sdf_fn_346(r#__sdf_p_112: &r#DiagnosticSet, r#__sdf_p_113: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    #[allow(unused_mut)] let mut r#__sdf_local_114 = __sdf_bytes_from_array([]);
    #[allow(unused_mut)] let mut r#__sdf_local_115 = {
    let _ = ();
true
};
    for __sdf_each_116 in (::core::clone::Clone::clone(&(((*r#__sdf_p_112)).0.r#diagnostics))).iter().cloned() {
    let r#__sdf_local_116 = __sdf_each_116;
    let r#__sdf_local_119 = (match &({
r#__sdf_fn_345(&r#__sdf_local_116, &(*r#__sdf_p_113))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_117 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_117))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_118 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_118)))
};
},
});
    let _ = {
    let r#__sdf_local_457 = r#__sdf_fn_370(&({
    let r#__sdf_local_454 = ::core::clone::Clone::clone(&(r#__sdf_local_114));
    let r#__sdf_local_455 = {
    let _ = ();
{
if (::core::clone::Clone::clone(&(r#__sdf_local_115))) {
__sdf_bytes_from_array([])
} else {
__sdf_bytes_from_array([{
    let _ = ();
10u8
}])
}
}
};
    let r#__sdf_local_456 = ::core::clone::Clone::clone(&(r#__sdf_local_119));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_454), ::core::convert::identity(r#__sdf_local_455), ::core::convert::identity(r#__sdf_local_456)])
}));
    let _ = ();
    r#__sdf_local_114 = ::core::convert::identity(r#__sdf_local_457);
::core::clone::Clone::clone(&(r#__sdf_local_114))
};
    let _ = {
    let r#__sdf_local_458 = {
    let _ = ();
false
};
    let _ = ();
    r#__sdf_local_115 = ::core::convert::identity(r#__sdf_local_458);
::core::clone::Clone::clone(&(r#__sdf_local_115))
};
    }
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Ok(::core::clone::Clone::clone(&(r#__sdf_local_114)))
};
  }
fn r#__sdf_fn_347() -> __SdfBytes {
    return __sdf_bytes_from_array([{
    let _ = ();
110u8
}, {
    let _ = ();
117u8
}, {
    let _ = ();
108u8
}, {
    let _ = ();
108u8
}]);
  }
fn r#__sdf_fn_348(r#__sdf_p_120: &__SdfSequence<__SdfBytes>) -> __SdfBytes {
    #[allow(unused_mut)] let mut r#__sdf_local_121 = __sdf_bytes_from_array([{
    let _ = ();
91u8
}]);
    #[allow(unused_mut)] let mut r#__sdf_local_122 = {
    let _ = ();
true
};
    for __sdf_each_123 in ({
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_120)))
}).iter().cloned() {
    let r#__sdf_local_123 = __sdf_each_123;
    let _ = {
    let r#__sdf_local_463 = r#__sdf_fn_370(&({
    let r#__sdf_local_460 = ::core::clone::Clone::clone(&(r#__sdf_local_121));
    let r#__sdf_local_461 = {
    let _ = ();
{
if (::core::clone::Clone::clone(&(r#__sdf_local_122))) {
__sdf_bytes_from_array([])
} else {
__sdf_bytes_from_array([{
    let _ = ();
44u8
}])
}
}
};
    let r#__sdf_local_462 = ::core::clone::Clone::clone(&(r#__sdf_local_123));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_460), ::core::convert::identity(r#__sdf_local_461), ::core::convert::identity(r#__sdf_local_462)])
}));
    let _ = ();
    r#__sdf_local_121 = ::core::convert::identity(r#__sdf_local_463);
::core::clone::Clone::clone(&(r#__sdf_local_121))
};
    let _ = {
    let r#__sdf_local_464 = {
    let _ = ();
false
};
    let _ = ();
    r#__sdf_local_122 = ::core::convert::identity(r#__sdf_local_464);
::core::clone::Clone::clone(&(r#__sdf_local_122))
};
    }
    return r#__sdf_fn_370(&({
    let r#__sdf_local_465 = ::core::clone::Clone::clone(&(r#__sdf_local_121));
    let r#__sdf_local_466 = __sdf_bytes_from_array([{
    let _ = ();
93u8
}]);
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_465), ::core::convert::identity(r#__sdf_local_466)])
}));
  }
fn r#__sdf_fn_349(r#__sdf_p_124: &::std::vec::Vec<::std::string::String>, r#__sdf_p_125: &__SdfSequence<__SdfBytes>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    #[allow(unused_mut)] let mut r#__sdf_local_126 = __sdf_bytes_from_array([{
    let _ = ();
123u8
}]);
    {
    #[allow(unused_mut)] let mut r#__sdf_local_127 = {
    let _ = ();
0u64
};
    while {
    let r#__sdf_local_468 = ::core::clone::Clone::clone(&(r#__sdf_local_127));
    let r#__sdf_local_469 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_124)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_468) < ::core::convert::identity(r#__sdf_local_469))
} {
    let r#__sdf_local_130 = (match &({
    let __sdf_arg_33_0_0 = ::core::primitive::u64::try_from(::core::clone::Clone::clone(&(r#__sdf_local_127))).expect("integer conversion out of range");
    let _ = &((*__sdf_project_index(&((*r#__sdf_p_124)), __sdf_arg_33_0_0)));
r#__sdf_fn_373(&((*__sdf_project_index(&((*r#__sdf_p_124)), __sdf_arg_33_0_0))))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_128 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_128))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_129 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_129)))
};
},
});
    let _ = {
    let r#__sdf_local_479 = r#__sdf_fn_370(&({
    let r#__sdf_local_474 = ::core::clone::Clone::clone(&(r#__sdf_local_126));
    let r#__sdf_local_475 = {
    let _ = ();
{
if ({
    let r#__sdf_local_470 = ::core::clone::Clone::clone(&(r#__sdf_local_127));
    let r#__sdf_local_471 = ::core::primitive::u64::try_from({
    let _ = ();
0i32
}).expect("integer conversion out of range");
    let _ = ();
(::core::convert::identity(r#__sdf_local_470) == ::core::convert::identity(r#__sdf_local_471))
}) {
__sdf_bytes_from_array([])
} else {
__sdf_bytes_from_array([{
    let _ = ();
44u8
}])
}
}
};
    let r#__sdf_local_476 = ::core::clone::Clone::clone(&(r#__sdf_local_130));
    let r#__sdf_local_477 = __sdf_bytes_from_array([{
    let _ = ();
58u8
}]);
    let r#__sdf_local_478 = {
    let r#__sdf_local_472 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_125)))
};
    let r#__sdf_local_473 = ::core::clone::Clone::clone(&(r#__sdf_local_127));
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_472), ::core::convert::identity(r#__sdf_local_473))
};
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_474), ::core::convert::identity(r#__sdf_local_475), ::core::convert::identity(r#__sdf_local_476), ::core::convert::identity(r#__sdf_local_477), ::core::convert::identity(r#__sdf_local_478)])
}));
    let _ = ();
    r#__sdf_local_126 = ::core::convert::identity(r#__sdf_local_479);
::core::clone::Clone::clone(&(r#__sdf_local_126))
};
    r#__sdf_local_127 = (r#__sdf_local_127).checked_add(1u64).expect("SDF counter step");
    }
    }
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Ok(r#__sdf_fn_370(&({
    let r#__sdf_local_480 = ::core::clone::Clone::clone(&(r#__sdf_local_126));
    let r#__sdf_local_481 = __sdf_bytes_from_array([{
    let _ = ();
125u8
}]);
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_480), ::core::convert::identity(r#__sdf_local_481)])
})))
};
  }
fn r#__sdf_fn_350(r#__sdf_p_131: &r#__SdfType670) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    return r#__sdf_fn_349(&({
    let r#__sdf_local_482 = {
    let _ = ();
String::from("offset")
};
    let r#__sdf_local_483 = {
    let _ = ();
String::from("line")
};
    let r#__sdf_local_484 = {
    let _ = ();
String::from("column")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_482), ::core::convert::identity(r#__sdf_local_483), ::core::convert::identity(r#__sdf_local_484)])
}), &({
    let r#__sdf_local_485 = {
r#__sdf_fn_371(&(((*r#__sdf_p_131)).r#offset))
};
    let r#__sdf_local_486 = {
r#__sdf_fn_371(&(((*r#__sdf_p_131)).r#line))
};
    let r#__sdf_local_487 = {
r#__sdf_fn_371(&(((*r#__sdf_p_131)).r#column))
};
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_485), ::core::convert::identity(r#__sdf_local_486), ::core::convert::identity(r#__sdf_local_487)])
}));
  }
fn r#__sdf_fn_351(r#__sdf_p_132: &r#__SdfType672) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_135 = (match &({
r#__sdf_fn_350(&(((*r#__sdf_p_132)).r#start))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_133 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_133))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_134 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_134)))
};
},
});
    let r#__sdf_local_138 = (match &({
r#__sdf_fn_350(&(((*r#__sdf_p_132)).r#end))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_136 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_136))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_137 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_137)))
};
},
});
    return r#__sdf_fn_349(&({
    let r#__sdf_local_488 = {
    let _ = ();
String::from("start")
};
    let r#__sdf_local_489 = {
    let _ = ();
String::from("end")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_488), ::core::convert::identity(r#__sdf_local_489)])
}), &({
    let r#__sdf_local_490 = ::core::clone::Clone::clone(&(r#__sdf_local_135));
    let r#__sdf_local_491 = ::core::clone::Clone::clone(&(r#__sdf_local_138));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_490), ::core::convert::identity(r#__sdf_local_491)])
}));
  }
fn r#__sdf_fn_352(r#__sdf_p_139: &r#__SdfType669, r#__sdf_p_140: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_143 = (match &({
r#__sdf_fn_377(&(*r#__sdf_p_139), &(*r#__sdf_p_140))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_141 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_141))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_142 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_142)))
};
},
});
    let r#__sdf_local_146 = (match &({
r#__sdf_fn_373(&(((r#__sdf_local_143).r#__sdf_field_341).r#source))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_144 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_144))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_145 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_145)))
};
},
});
    let r#__sdf_local_150 = (match &(::core::clone::Clone::clone(&(((r#__sdf_local_143).r#__sdf_field_341).r#text))) {
::core::option::Option::Some(__sdf_payload) => {
    let r#__sdf_local_147 = ::core::clone::Clone::clone(__sdf_payload);
(match &({
r#__sdf_fn_351(&r#__sdf_local_147)
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_148 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_148))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_149 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_149)))
};
},
})
},
::core::option::Option::None => {
{
    let _ = ();
r#__sdf_fn_347()
}
},
});
    let r#__sdf_local_157 = (match &(::core::clone::Clone::clone(&((r#__sdf_local_143).r#__sdf_field_342))) {
::core::option::Option::Some(__sdf_payload) => {
    let r#__sdf_local_151 = ::core::clone::Clone::clone(__sdf_payload);
    let r#__sdf_local_154 = (match &({
r#__sdf_fn_369(&((r#__sdf_local_151).r#bytes))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_152 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_152))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_153 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_153)))
};
},
});
(match &({
r#__sdf_fn_373(&r#__sdf_local_154)
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_155 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_155))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_156 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_156)))
};
},
})
},
::core::option::Option::None => {
{
    let _ = ();
r#__sdf_fn_347()
}
},
});
    return r#__sdf_fn_349(&({
    let r#__sdf_local_492 = {
    let _ = ();
String::from("source")
};
    let r#__sdf_local_493 = {
    let _ = ();
String::from("start")
};
    let r#__sdf_local_494 = {
    let _ = ();
String::from("end")
};
    let r#__sdf_local_495 = {
    let _ = ();
String::from("text")
};
    let r#__sdf_local_496 = {
    let _ = ();
String::from("source_line")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_492), ::core::convert::identity(r#__sdf_local_493), ::core::convert::identity(r#__sdf_local_494), ::core::convert::identity(r#__sdf_local_495), ::core::convert::identity(r#__sdf_local_496)])
}), &({
    let r#__sdf_local_497 = ::core::clone::Clone::clone(&(r#__sdf_local_146));
    let r#__sdf_local_498 = {
r#__sdf_fn_371(&(((r#__sdf_local_143).r#__sdf_field_341).r#start))
};
    let r#__sdf_local_499 = {
r#__sdf_fn_371(&(((r#__sdf_local_143).r#__sdf_field_341).r#end))
};
    let r#__sdf_local_500 = ::core::clone::Clone::clone(&(r#__sdf_local_150));
    let r#__sdf_local_501 = ::core::clone::Clone::clone(&(r#__sdf_local_157));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_497), ::core::convert::identity(r#__sdf_local_498), ::core::convert::identity(r#__sdf_local_499), ::core::convert::identity(r#__sdf_local_500), ::core::convert::identity(r#__sdf_local_501)])
}));
  }
fn r#__sdf_fn_353(r#__sdf_p_158: &r#MessageArg) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_161 = (match &({
r#__sdf_fn_373(&(((*r#__sdf_p_158)).0.r#name))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_159 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_159))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_160 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_160)))
};
},
});
    let r#__sdf_local_164 = (match &({
r#__sdf_fn_373(&(((*r#__sdf_p_158)).0.r#value))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_162 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_162))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_163 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_163)))
};
},
});
    return r#__sdf_fn_349(&({
    let r#__sdf_local_502 = {
    let _ = ();
String::from("name")
};
    let r#__sdf_local_503 = {
    let _ = ();
String::from("value")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_502), ::core::convert::identity(r#__sdf_local_503)])
}), &({
    let r#__sdf_local_504 = ::core::clone::Clone::clone(&(r#__sdf_local_161));
    let r#__sdf_local_505 = ::core::clone::Clone::clone(&(r#__sdf_local_164));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_504), ::core::convert::identity(r#__sdf_local_505)])
}));
  }
fn r#__sdf_fn_354(r#__sdf_p_165: &r#Message) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_168 = (match &({
r#__sdf_fn_373(&(((*r#__sdf_p_165)).0.r#fallback))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_166 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_166))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_167 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_167)))
};
},
});
    let r#__sdf_local_172 = {
    #[allow(unused_mut, unused_assignments)]
    let mut r#__sdf_local_507: ::core::option::Option<__SdfBytes> = ::core::option::Option::None;
    {
    let _ = &(((*r#__sdf_p_165)).0.r#key);
    r#__sdf_local_507 = ::core::option::Option::Some((match &(((*r#__sdf_p_165)).0.r#key) {
::core::option::Option::Some(_) => {
(match &({
#[allow(unused_assignments)] let mut __sdf_arg_25_0 = None;
__sdf_arg_25_0 = Some(&((*(((*r#__sdf_p_165)).0.r#key).as_ref().expect("checked Optional payload"))));
r#__sdf_fn_373(__sdf_arg_25_0.expect("prepared projection"))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_170 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_170))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_171 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_171)))
};
},
})
},
::core::option::Option::None => {
{
    let _ = ();
r#__sdf_fn_347()
}
},
}));
    }
::core::clone::Clone::clone(&((*r#__sdf_local_507.as_ref().expect("uninitialized value slot"))))
};
    let r#__sdf_local_176 = {
    let _ = ();
{ let (__sdf_count, mut __sdf_items) = __sdf_sequence_storage::<__SdfBytes>({
    let r#__sdf_local_508 = ::core::clone::Clone::clone(&(((*r#__sdf_p_165)).0.r#arguments));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_508)))
}); for r#__sdf_local_173 in 0..__sdf_count {
__sdf_items.push({
(match &({
    let __sdf_arg_60_0_0 = ::core::primitive::u64::try_from(::core::clone::Clone::clone(&(r#__sdf_local_173))).expect("integer conversion out of range");
    let _ = &((*__sdf_project_index(&(((*r#__sdf_p_165)).0.r#arguments), __sdf_arg_60_0_0)));
r#__sdf_fn_353(&((*__sdf_project_index(&(((*r#__sdf_p_165)).0.r#arguments), __sdf_arg_60_0_0))))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_174 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_174))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_175 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_175)))
};
},
})
});
} __sdf_seq_from_vec(__sdf_items) }
};
    return r#__sdf_fn_349(&({
    let r#__sdf_local_509 = {
    let _ = ();
String::from("fallback")
};
    let r#__sdf_local_510 = {
    let _ = ();
String::from("key")
};
    let r#__sdf_local_511 = {
    let _ = ();
String::from("arguments")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_509), ::core::convert::identity(r#__sdf_local_510), ::core::convert::identity(r#__sdf_local_511)])
}), &({
    let r#__sdf_local_512 = ::core::clone::Clone::clone(&(r#__sdf_local_168));
    let r#__sdf_local_513 = ::core::clone::Clone::clone(&(r#__sdf_local_172));
    let r#__sdf_local_514 = {
r#__sdf_fn_348(&r#__sdf_local_176)
};
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_512), ::core::convert::identity(r#__sdf_local_513), ::core::convert::identity(r#__sdf_local_514)])
}));
  }
fn r#__sdf_fn_355(r#__sdf_p_177: &r#Label, r#__sdf_p_178: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_181 = (match &({
r#__sdf_fn_352(&(((*r#__sdf_p_177)).0.r#location), &(*r#__sdf_p_178))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_179 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_179))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_180 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_180)))
};
},
});
    let r#__sdf_local_185 = {
    #[allow(unused_mut, unused_assignments)]
    let mut r#__sdf_local_516: ::core::option::Option<__SdfBytes> = ::core::option::Option::None;
    {
    let _ = &(((*r#__sdf_p_177)).0.r#message);
    r#__sdf_local_516 = ::core::option::Option::Some((match &(((*r#__sdf_p_177)).0.r#message) {
::core::option::Option::Some(_) => {
(match &({
#[allow(unused_assignments)] let mut __sdf_arg_25_0 = None;
__sdf_arg_25_0 = Some(&((*(((*r#__sdf_p_177)).0.r#message).as_ref().expect("checked Optional payload"))));
r#__sdf_fn_354(__sdf_arg_25_0.expect("prepared projection"))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_183 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_183))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_184 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_184)))
};
},
})
},
::core::option::Option::None => {
{
    let _ = ();
r#__sdf_fn_347()
}
},
}));
    }
::core::clone::Clone::clone(&((*r#__sdf_local_516.as_ref().expect("uninitialized value slot"))))
};
    return r#__sdf_fn_349(&({
    let r#__sdf_local_517 = {
    let _ = ();
String::from("location")
};
    let r#__sdf_local_518 = {
    let _ = ();
String::from("message")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_517), ::core::convert::identity(r#__sdf_local_518)])
}), &({
    let r#__sdf_local_519 = ::core::clone::Clone::clone(&(r#__sdf_local_181));
    let r#__sdf_local_520 = ::core::clone::Clone::clone(&(r#__sdf_local_185));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_519), ::core::convert::identity(r#__sdf_local_520)])
}));
  }
fn r#__sdf_fn_356(r#__sdf_p_186: &r#TextEdit, r#__sdf_p_187: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_190 = (match &({
r#__sdf_fn_352(&(((*r#__sdf_p_186)).0.r#location), &(*r#__sdf_p_187))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_188 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_188))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_189 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_189)))
};
},
});
    let r#__sdf_local_193 = (match &({
r#__sdf_fn_373(&(((*r#__sdf_p_186)).0.r#replacement))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_191 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_191))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_192 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_192)))
};
},
});
    return r#__sdf_fn_349(&({
    let r#__sdf_local_521 = {
    let _ = ();
String::from("location")
};
    let r#__sdf_local_522 = {
    let _ = ();
String::from("replacement")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_521), ::core::convert::identity(r#__sdf_local_522)])
}), &({
    let r#__sdf_local_523 = ::core::clone::Clone::clone(&(r#__sdf_local_190));
    let r#__sdf_local_524 = ::core::clone::Clone::clone(&(r#__sdf_local_193));
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_523), ::core::convert::identity(r#__sdf_local_524)])
}));
  }
fn r#__sdf_fn_357(r#__sdf_p_194: &r#SuggestedFix, r#__sdf_p_195: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_198 = (match &({
r#__sdf_fn_354(&(((*r#__sdf_p_194)).0.r#message))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_196 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_196))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_197 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_197)))
};
},
});
    let r#__sdf_local_202 = {
    let _ = ();
{ let (__sdf_count, mut __sdf_items) = __sdf_sequence_storage::<__SdfBytes>({
    let r#__sdf_local_525 = ::core::clone::Clone::clone(&(((*r#__sdf_p_194)).0.r#edits));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_525)))
}); for r#__sdf_local_199 in 0..__sdf_count {
__sdf_items.push({
(match &({
    let __sdf_arg_31_0_0 = ::core::primitive::u64::try_from(::core::clone::Clone::clone(&(r#__sdf_local_199))).expect("integer conversion out of range");
    let _ = &((*__sdf_project_index(&(((*r#__sdf_p_194)).0.r#edits), __sdf_arg_31_0_0)));
r#__sdf_fn_356(&((*__sdf_project_index(&(((*r#__sdf_p_194)).0.r#edits), __sdf_arg_31_0_0))), &(*r#__sdf_p_195))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_200 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_200))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_201 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_201)))
};
},
})
});
} __sdf_seq_from_vec(__sdf_items) }
};
    return r#__sdf_fn_349(&({
    let r#__sdf_local_526 = {
    let _ = ();
String::from("message")
};
    let r#__sdf_local_527 = {
    let _ = ();
String::from("edits")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_526), ::core::convert::identity(r#__sdf_local_527)])
}), &({
    let r#__sdf_local_528 = ::core::clone::Clone::clone(&(r#__sdf_local_198));
    let r#__sdf_local_529 = {
r#__sdf_fn_348(&r#__sdf_local_202)
};
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_528), ::core::convert::identity(r#__sdf_local_529)])
}));
  }
fn r#__sdf_fn_358(r#__sdf_p_203: &r#Diagnostic, r#__sdf_p_204: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_207 = (match &({
r#__sdf_fn_373(&(((*r#__sdf_p_203)).0.r#severity))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_205 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_205))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_206 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_206)))
};
},
});
    let r#__sdf_local_211 = {
    #[allow(unused_mut, unused_assignments)]
    let mut r#__sdf_local_531: ::core::option::Option<__SdfBytes> = ::core::option::Option::None;
    {
    let _ = &(((*r#__sdf_p_203)).0.r#code);
    r#__sdf_local_531 = ::core::option::Option::Some((match &(((*r#__sdf_p_203)).0.r#code) {
::core::option::Option::Some(_) => {
(match &({
#[allow(unused_assignments)] let mut __sdf_arg_25_0 = None;
__sdf_arg_25_0 = Some(&((*(((*r#__sdf_p_203)).0.r#code).as_ref().expect("checked Optional payload"))));
r#__sdf_fn_373(__sdf_arg_25_0.expect("prepared projection"))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_209 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_209))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_210 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_210)))
};
},
})
},
::core::option::Option::None => {
{
    let _ = ();
r#__sdf_fn_347()
}
},
}));
    }
::core::clone::Clone::clone(&((*r#__sdf_local_531.as_ref().expect("uninitialized value slot"))))
};
    let r#__sdf_local_214 = (match &({
r#__sdf_fn_354(&(((*r#__sdf_p_203)).0.r#message))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_212 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_212))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_213 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_213)))
};
},
});
    let r#__sdf_local_218 = {
    #[allow(unused_mut, unused_assignments)]
    let mut r#__sdf_local_533: ::core::option::Option<__SdfBytes> = ::core::option::Option::None;
    {
    let _ = &(((*r#__sdf_p_203)).0.r#primary);
    r#__sdf_local_533 = ::core::option::Option::Some((match &(((*r#__sdf_p_203)).0.r#primary) {
::core::option::Option::Some(_) => {
(match &({
#[allow(unused_assignments)] let mut __sdf_arg_67_0 = None;
__sdf_arg_67_0 = Some(&((*(((*r#__sdf_p_203)).0.r#primary).as_ref().expect("checked Optional payload"))));
r#__sdf_fn_352(__sdf_arg_67_0.expect("prepared projection"), &(*r#__sdf_p_204))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_216 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_216))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_217 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_217)))
};
},
})
},
::core::option::Option::None => {
{
    let _ = ();
r#__sdf_fn_347()
}
},
}));
    }
::core::clone::Clone::clone(&((*r#__sdf_local_533.as_ref().expect("uninitialized value slot"))))
};
    let r#__sdf_local_222 = {
    let _ = ();
{ let (__sdf_count, mut __sdf_items) = __sdf_sequence_storage::<__SdfBytes>({
    let r#__sdf_local_534 = ::core::clone::Clone::clone(&(((*r#__sdf_p_203)).0.r#labels));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_534)))
}); for r#__sdf_local_219 in 0..__sdf_count {
__sdf_items.push({
(match &({
    let __sdf_arg_102_0_0 = ::core::primitive::u64::try_from(::core::clone::Clone::clone(&(r#__sdf_local_219))).expect("integer conversion out of range");
    let _ = &((*__sdf_project_index(&(((*r#__sdf_p_203)).0.r#labels), __sdf_arg_102_0_0)));
r#__sdf_fn_355(&((*__sdf_project_index(&(((*r#__sdf_p_203)).0.r#labels), __sdf_arg_102_0_0))), &(*r#__sdf_p_204))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_220 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_220))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_221 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_221)))
};
},
})
});
} __sdf_seq_from_vec(__sdf_items) }
};
    let r#__sdf_local_226 = {
    let _ = ();
{ let (__sdf_count, mut __sdf_items) = __sdf_sequence_storage::<__SdfBytes>({
    let r#__sdf_local_535 = ::core::clone::Clone::clone(&(((*r#__sdf_p_203)).0.r#notes));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_535)))
}); for r#__sdf_local_223 in 0..__sdf_count {
__sdf_items.push({
(match &({
    let __sdf_arg_132_0_0 = ::core::primitive::u64::try_from(::core::clone::Clone::clone(&(r#__sdf_local_223))).expect("integer conversion out of range");
    let _ = &((*__sdf_project_index(&(((*r#__sdf_p_203)).0.r#notes), __sdf_arg_132_0_0)));
r#__sdf_fn_354(&((*__sdf_project_index(&(((*r#__sdf_p_203)).0.r#notes), __sdf_arg_132_0_0))))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_224 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_224))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_225 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_225)))
};
},
})
});
} __sdf_seq_from_vec(__sdf_items) }
};
    let r#__sdf_local_230 = {
    let _ = ();
{ let (__sdf_count, mut __sdf_items) = __sdf_sequence_storage::<__SdfBytes>({
    let r#__sdf_local_536 = ::core::clone::Clone::clone(&(((*r#__sdf_p_203)).0.r#fixes));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_536)))
}); for r#__sdf_local_227 in 0..__sdf_count {
__sdf_items.push({
(match &({
    let __sdf_arg_162_0_0 = ::core::primitive::u64::try_from(::core::clone::Clone::clone(&(r#__sdf_local_227))).expect("integer conversion out of range");
    let _ = &((*__sdf_project_index(&(((*r#__sdf_p_203)).0.r#fixes), __sdf_arg_162_0_0)));
r#__sdf_fn_357(&((*__sdf_project_index(&(((*r#__sdf_p_203)).0.r#fixes), __sdf_arg_162_0_0))), &(*r#__sdf_p_204))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_228 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_228))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_229 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_229)))
};
},
})
});
} __sdf_seq_from_vec(__sdf_items) }
};
    return r#__sdf_fn_349(&({
    let r#__sdf_local_537 = {
    let _ = ();
String::from("severity")
};
    let r#__sdf_local_538 = {
    let _ = ();
String::from("code")
};
    let r#__sdf_local_539 = {
    let _ = ();
String::from("message")
};
    let r#__sdf_local_540 = {
    let _ = ();
String::from("primary")
};
    let r#__sdf_local_541 = {
    let _ = ();
String::from("labels")
};
    let r#__sdf_local_542 = {
    let _ = ();
String::from("notes")
};
    let r#__sdf_local_543 = {
    let _ = ();
String::from("fixes")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_537), ::core::convert::identity(r#__sdf_local_538), ::core::convert::identity(r#__sdf_local_539), ::core::convert::identity(r#__sdf_local_540), ::core::convert::identity(r#__sdf_local_541), ::core::convert::identity(r#__sdf_local_542), ::core::convert::identity(r#__sdf_local_543)])
}), &({
    let r#__sdf_local_544 = ::core::clone::Clone::clone(&(r#__sdf_local_207));
    let r#__sdf_local_545 = ::core::clone::Clone::clone(&(r#__sdf_local_211));
    let r#__sdf_local_546 = ::core::clone::Clone::clone(&(r#__sdf_local_214));
    let r#__sdf_local_547 = ::core::clone::Clone::clone(&(r#__sdf_local_218));
    let r#__sdf_local_548 = {
r#__sdf_fn_348(&r#__sdf_local_222)
};
    let r#__sdf_local_549 = {
r#__sdf_fn_348(&r#__sdf_local_226)
};
    let r#__sdf_local_550 = {
r#__sdf_fn_348(&r#__sdf_local_230)
};
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_544), ::core::convert::identity(r#__sdf_local_545), ::core::convert::identity(r#__sdf_local_546), ::core::convert::identity(r#__sdf_local_547), ::core::convert::identity(r#__sdf_local_548), ::core::convert::identity(r#__sdf_local_549), ::core::convert::identity(r#__sdf_local_550)])
}));
  }
fn r#__sdf_fn_359(r#__sdf_p_231: &r#DiagnosticSet, r#__sdf_p_232: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_236 = {
    let _ = ();
{ let (__sdf_count, mut __sdf_items) = __sdf_sequence_storage::<__SdfBytes>({
    let r#__sdf_local_551 = ::core::clone::Clone::clone(&(((*r#__sdf_p_231)).0.r#diagnostics));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_551)))
}); for r#__sdf_local_233 in 0..__sdf_count {
__sdf_items.push({
(match &({
    let __sdf_arg_18_0_0 = ::core::primitive::u64::try_from(::core::clone::Clone::clone(&(r#__sdf_local_233))).expect("integer conversion out of range");
    let _ = &((*__sdf_project_index(&(((*r#__sdf_p_231)).0.r#diagnostics), __sdf_arg_18_0_0)));
r#__sdf_fn_358(&((*__sdf_project_index(&(((*r#__sdf_p_231)).0.r#diagnostics), __sdf_arg_18_0_0))), &(*r#__sdf_p_232))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_234 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_234))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_235 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_235)))
};
},
})
});
} __sdf_seq_from_vec(__sdf_items) }
};
    return r#__sdf_fn_349(&({
    let r#__sdf_local_552 = {
    let _ = ();
String::from("diagnostics")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_552)])
}), &({
    let r#__sdf_local_553 = {
r#__sdf_fn_348(&r#__sdf_local_236)
};
    let _ = ();
__sdf_seq_from_array::<__SdfBytes, _>([::core::convert::identity(r#__sdf_local_553)])
}));
  }
pub fn r#make_MessageArg(r#__sdf_p_237: ::std::string::String, r#__sdf_p_238: ::std::string::String) -> r#MessageArg {
    return {
    let r#__sdf_local_554 = ::core::clone::Clone::clone(&(r#__sdf_p_237));
    let r#__sdf_local_555 = ::core::clone::Clone::clone(&(r#__sdf_p_238));
    let _ = ();
r#MessageArg(__sdf_record_fields_311{r#name: ::core::convert::identity(r#__sdf_local_554), r#value: ::core::convert::identity(r#__sdf_local_555)})
};
  }
pub fn r#make_Message(r#__sdf_p_239: ::std::string::String, r#__sdf_p_240: ::core::option::Option<::std::string::String>, r#__sdf_p_241: ::std::vec::Vec<r#MessageArg>) -> r#Message {
    return {
    let r#__sdf_local_556 = ::core::clone::Clone::clone(&(r#__sdf_p_239));
    let r#__sdf_local_557 = ::core::clone::Clone::clone(&(r#__sdf_p_240));
    let r#__sdf_local_558 = ::core::clone::Clone::clone(&(r#__sdf_p_241));
    let _ = ();
r#Message(__sdf_record_fields_314{r#fallback: ::core::convert::identity(r#__sdf_local_556), r#key: ::core::convert::identity(r#__sdf_local_557), r#arguments: ::core::convert::identity(r#__sdf_local_558)})
};
  }
pub fn r#make_Label(r#__sdf_p_242: r#__SdfType669, r#__sdf_p_243: ::core::option::Option<r#Message>) -> r#Label {
    return {
    let r#__sdf_local_559 = ::core::clone::Clone::clone(&(r#__sdf_p_242));
    let r#__sdf_local_560 = ::core::clone::Clone::clone(&(r#__sdf_p_243));
    let _ = ();
r#Label(__sdf_record_fields_318{r#location: ::core::convert::identity(r#__sdf_local_559), r#message: ::core::convert::identity(r#__sdf_local_560)})
};
  }
pub fn r#make_TextEdit(r#__sdf_p_244: r#__SdfType669, r#__sdf_p_245: ::std::string::String) -> r#TextEdit {
    return {
    let r#__sdf_local_561 = ::core::clone::Clone::clone(&(r#__sdf_p_244));
    let r#__sdf_local_562 = ::core::clone::Clone::clone(&(r#__sdf_p_245));
    let _ = ();
r#TextEdit(__sdf_record_fields_321{r#location: ::core::convert::identity(r#__sdf_local_561), r#replacement: ::core::convert::identity(r#__sdf_local_562)})
};
  }
pub fn r#make_SuggestedFix(r#__sdf_p_246: r#Message, r#__sdf_p_247: ::std::vec::Vec<r#TextEdit>) -> r#SuggestedFix {
    return {
    let r#__sdf_local_563 = ::core::clone::Clone::clone(&(r#__sdf_p_246));
    let r#__sdf_local_564 = ::core::clone::Clone::clone(&(r#__sdf_p_247));
    let _ = ();
r#SuggestedFix(__sdf_record_fields_324{r#message: ::core::convert::identity(r#__sdf_local_563), r#edits: ::core::convert::identity(r#__sdf_local_564)})
};
  }
pub fn r#make_Diagnostic(r#__sdf_p_248: ::std::string::String, r#__sdf_p_249: ::core::option::Option<::std::string::String>, r#__sdf_p_250: r#Message, r#__sdf_p_251: ::core::option::Option<r#__SdfType669>, r#__sdf_p_252: ::std::vec::Vec<r#Label>, r#__sdf_p_253: ::std::vec::Vec<r#Message>, r#__sdf_p_254: ::std::vec::Vec<r#SuggestedFix>) -> r#Diagnostic {
    return {
    let r#__sdf_local_565 = ::core::clone::Clone::clone(&(r#__sdf_p_248));
    let r#__sdf_local_566 = ::core::clone::Clone::clone(&(r#__sdf_p_249));
    let r#__sdf_local_567 = ::core::clone::Clone::clone(&(r#__sdf_p_250));
    let r#__sdf_local_568 = ::core::clone::Clone::clone(&(r#__sdf_p_251));
    let r#__sdf_local_569 = ::core::clone::Clone::clone(&(r#__sdf_p_252));
    let r#__sdf_local_570 = ::core::clone::Clone::clone(&(r#__sdf_p_253));
    let r#__sdf_local_571 = ::core::clone::Clone::clone(&(r#__sdf_p_254));
    let _ = ();
r#Diagnostic(__sdf_record_fields_327{r#severity: ::core::convert::identity(r#__sdf_local_565), r#code: ::core::convert::identity(r#__sdf_local_566), r#message: ::core::convert::identity(r#__sdf_local_567), r#primary: ::core::convert::identity(r#__sdf_local_568), r#labels: ::core::convert::identity(r#__sdf_local_569), r#notes: ::core::convert::identity(r#__sdf_local_570), r#fixes: ::core::convert::identity(r#__sdf_local_571)})
};
  }
pub fn r#make_DiagnosticSet(r#__sdf_p_255: ::std::vec::Vec<r#Diagnostic>) -> r#DiagnosticSet {
    return {
    let r#__sdf_local_572 = ::core::clone::Clone::clone(&(r#__sdf_p_255));
    let _ = ();
r#DiagnosticSet(__sdf_record_fields_335{r#diagnostics: ::core::convert::identity(r#__sdf_local_572)})
};
  }
pub fn r#make_SourceSnapshot(r#__sdf_p_256: ::std::string::String, r#__sdf_p_257: __SdfBytes) -> r#SourceSnapshot {
    return {
    let r#__sdf_local_573 = ::core::clone::Clone::clone(&(r#__sdf_p_256));
    let r#__sdf_local_574 = ::core::clone::Clone::clone(&(r#__sdf_p_257));
    let _ = ();
r#SourceSnapshot(__sdf_record_fields_337{r#source: ::core::convert::identity(r#__sdf_local_573), r#input: ::core::convert::identity(r#__sdf_local_574)})
};
  }
fn r#__sdf_fn_368(r#__sdf_p_258: &::std::string::String) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    return (match &({
    let _ = ();
r#__sdf_fn_664({
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_258)))
}, {
    let _ = ();
18446744073709551615u64
})
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_259 = ::core::clone::Clone::clone(__sdf_payload);
{
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Ok(::core::clone::Clone::clone(&(r#__sdf_local_259)))
}
},
::core::result::Result::Err(_) => {
{
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-text")
})
}
},
});
  }
fn r#__sdf_fn_369(r#__sdf_p_260: &__SdfBytes) -> ::core::result::Result<::std::string::String, ::std::string::String> {
    return (match &({
    let _ = ();
r#__sdf_fn_665({
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_260)))
}, {
    let _ = ();
18446744073709551615u64
})
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_261 = ::core::clone::Clone::clone(__sdf_payload);
{
    let _ = ();
::core::result::Result::<::std::string::String, ::std::string::String>::Ok(::core::clone::Clone::clone(&(r#__sdf_local_261)))
}
},
::core::result::Result::Err(_) => {
{
    let _ = ();
::core::result::Result::<::std::string::String, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-text")
})
}
},
});
  }
fn r#__sdf_fn_370(r#__sdf_p_262: &__SdfSequence<__SdfBytes>) -> __SdfBytes {
    #[allow(unused_mut)] let mut r#__sdf_local_263 = __sdf_bytes_from_array([]);
    for __sdf_each_264 in ({
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_262)))
}).iter().cloned() {
    let r#__sdf_local_264 = __sdf_each_264;
    let _ = {
    let r#__sdf_local_576 = {
    let _ = ();
r#__sdf_fn_666(::core::clone::Clone::clone(&(r#__sdf_local_263)), ::core::clone::Clone::clone(&(r#__sdf_local_264)))
};
    let _ = ();
    r#__sdf_local_263 = ::core::convert::identity(r#__sdf_local_576);
::core::clone::Clone::clone(&(r#__sdf_local_263))
};
    }
    return ::core::clone::Clone::clone(&(r#__sdf_local_263));
  }
fn r#__sdf_fn_371(r#__sdf_p_265: &::core::primitive::u64) -> __SdfBytes {
    #[allow(unused_mut)] let mut r#__sdf_local_266 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_265)))
};
    #[allow(unused_mut)] let mut r#__sdf_local_267 = __sdf_bytes_from_array([]);
    #[allow(unused_labels)]
    '__sdf_loop_577: loop {
    #[allow(unused_labels)]
    '__sdf_next_577: {
    let r#__sdf_local_268 = {
    let r#__sdf_local_584 = {
    let r#__sdf_local_582 = {
    let _ = ();
48u64
};
    let r#__sdf_local_583 = {
    let r#__sdf_local_580 = ::core::clone::Clone::clone(&(r#__sdf_local_266));
    let r#__sdf_local_581 = {
    let _ = ();
10u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_580)).checked_rem(::core::convert::identity(r#__sdf_local_581)).expect("checked remainder")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_582)).checked_add(::core::convert::identity(r#__sdf_local_583)).expect("checked addition")
};
    let _ = ();
::core::primitive::u8::try_from(::core::convert::identity(r#__sdf_local_584)).expect("integer conversion out of range")
};
    let _ = {
    let r#__sdf_local_585 = {
    let _ = ();
r#__sdf_fn_666(__sdf_bytes_from_array([::core::clone::Clone::clone(&(r#__sdf_local_268))]), ::core::clone::Clone::clone(&(r#__sdf_local_267)))
};
    let _ = ();
    r#__sdf_local_267 = ::core::convert::identity(r#__sdf_local_585);
::core::clone::Clone::clone(&(r#__sdf_local_267))
};
    let _ = {
    let r#__sdf_local_588 = {
    let r#__sdf_local_586 = ::core::clone::Clone::clone(&(r#__sdf_local_266));
    let r#__sdf_local_587 = {
    let _ = ();
10u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_586)).checked_div(::core::convert::identity(r#__sdf_local_587)).expect("checked division")
};
    let _ = ();
    r#__sdf_local_266 = ::core::convert::identity(r#__sdf_local_588);
::core::clone::Clone::clone(&(r#__sdf_local_266))
};
    }
    #[allow(unused_labels)]
    '__sdf_test_577: loop {
    #[allow(unused_labels)]
    '__sdf_next_577: {
    if (!({
    let r#__sdf_local_578 = ::core::clone::Clone::clone(&(r#__sdf_local_266));
    let r#__sdf_local_579 = ::core::primitive::u64::try_from({
    let _ = ();
0i32
}).expect("integer conversion out of range");
    let _ = ();
(::core::convert::identity(r#__sdf_local_578) > ::core::convert::identity(r#__sdf_local_579))
})) {
    break '__sdf_loop_577;
    }
    break '__sdf_test_577;
    }
    }
    }
    return ::core::clone::Clone::clone(&(r#__sdf_local_267));
  }
fn r#__sdf_fn_372(r#__sdf_p_269: &::core::primitive::u8) -> ::core::primitive::u8 {
    return {
    let _ = ();
{
if ({
    let r#__sdf_local_589 = ::core::primitive::i32::try_from({
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_269)))
}).expect("integer conversion out of range");
    let r#__sdf_local_590 = {
    let _ = ();
10i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_589) < ::core::convert::identity(r#__sdf_local_590))
}) {
{
    let r#__sdf_local_593 = {
    let r#__sdf_local_591 = {
    let _ = ();
48i32
};
    let r#__sdf_local_592 = ::core::primitive::i32::try_from({
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_269)))
}).expect("integer conversion out of range");
    let _ = ();
(::core::convert::identity(r#__sdf_local_591)).checked_add(::core::convert::identity(r#__sdf_local_592)).expect("checked addition")
};
    let _ = ();
::core::primitive::u8::try_from(::core::convert::identity(r#__sdf_local_593)).expect("integer conversion out of range")
}
} else {
{
    let r#__sdf_local_596 = {
    let r#__sdf_local_594 = {
    let _ = ();
87i32
};
    let r#__sdf_local_595 = ::core::primitive::i32::try_from({
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_269)))
}).expect("integer conversion out of range");
    let _ = ();
(::core::convert::identity(r#__sdf_local_594)).checked_add(::core::convert::identity(r#__sdf_local_595)).expect("checked addition")
};
    let _ = ();
::core::primitive::u8::try_from(::core::convert::identity(r#__sdf_local_596)).expect("integer conversion out of range")
}
}
}
};
  }
fn r#__sdf_fn_373(r#__sdf_p_270: &::std::string::String) -> ::core::result::Result<__SdfBytes, ::std::string::String> {
    let r#__sdf_local_273 = (match &({
r#__sdf_fn_368(&(*r#__sdf_p_270))
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_271 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_271))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_272 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_272)))
};
},
});
    #[allow(unused_mut)] let mut r#__sdf_local_274 = __sdf_bytes_from_array([{
    let _ = ();
34u8
}]);
    {
    #[allow(unused_mut)] let mut r#__sdf_local_275 = {
    let _ = ();
0u64
};
    while {
    let r#__sdf_local_598 = ::core::clone::Clone::clone(&(r#__sdf_local_275));
    let r#__sdf_local_599 = __sdf_bytes_len(::core::clone::Clone::clone(&(r#__sdf_local_273)));
    let _ = ();
(::core::convert::identity(r#__sdf_local_598) < ::core::convert::identity(r#__sdf_local_599))
} {
    let r#__sdf_local_276 = __sdf_bytes_read(::core::clone::Clone::clone(&(r#__sdf_local_273)), ::core::clone::Clone::clone(&(r#__sdf_local_275)));
    let r#__sdf_local_277 = {
    let _ = ();
{
if ({
    let r#__sdf_local_600 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_276))).expect("integer conversion out of range");
    let r#__sdf_local_601 = {
    let _ = ();
32i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_600) < ::core::convert::identity(r#__sdf_local_601))
}) {
__sdf_bytes_from_array([{
    let _ = ();
92u8
}, {
    let _ = ();
117u8
}, {
    let _ = ();
48u8
}, {
    let _ = ();
48u8
}, r#__sdf_fn_372(&({
    let r#__sdf_local_604 = {
    let r#__sdf_local_602 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_276))).expect("integer conversion out of range");
    let r#__sdf_local_603 = {
    let _ = ();
16i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_602)).checked_div(::core::convert::identity(r#__sdf_local_603)).expect("checked division")
};
    let _ = ();
::core::primitive::u8::try_from(::core::convert::identity(r#__sdf_local_604)).expect("integer conversion out of range")
})), r#__sdf_fn_372(&({
    let r#__sdf_local_607 = {
    let r#__sdf_local_605 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_276))).expect("integer conversion out of range");
    let r#__sdf_local_606 = {
    let _ = ();
16i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_605)).checked_rem(::core::convert::identity(r#__sdf_local_606)).expect("checked remainder")
};
    let _ = ();
::core::primitive::u8::try_from(::core::convert::identity(r#__sdf_local_607)).expect("integer conversion out of range")
}))])
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_608 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_276))).expect("integer conversion out of range");
    let r#__sdf_local_609 = {
    let _ = ();
34i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_608) == ::core::convert::identity(r#__sdf_local_609))
}) {
__sdf_bytes_from_array([{
    let _ = ();
92u8
}, ::core::clone::Clone::clone(&(r#__sdf_local_276))])
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_610 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_276))).expect("integer conversion out of range");
    let r#__sdf_local_611 = {
    let _ = ();
92i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_610) == ::core::convert::identity(r#__sdf_local_611))
}) {
__sdf_bytes_from_array([{
    let _ = ();
92u8
}, ::core::clone::Clone::clone(&(r#__sdf_local_276))])
} else {
__sdf_bytes_from_array([::core::clone::Clone::clone(&(r#__sdf_local_276))])
}
}
}
}
}
}
}
}
};
    let _ = {
    let r#__sdf_local_612 = {
    let _ = ();
r#__sdf_fn_666(::core::clone::Clone::clone(&(r#__sdf_local_274)), ::core::clone::Clone::clone(&(r#__sdf_local_277)))
};
    let _ = ();
    r#__sdf_local_274 = ::core::convert::identity(r#__sdf_local_612);
::core::clone::Clone::clone(&(r#__sdf_local_274))
};
    r#__sdf_local_275 = (r#__sdf_local_275).checked_add(1u64).expect("SDF counter step");
    }
    }
    return {
    let _ = ();
::core::result::Result::<__SdfBytes, ::std::string::String>::Ok({
    let _ = ();
r#__sdf_fn_666(::core::clone::Clone::clone(&(r#__sdf_local_274)), __sdf_bytes_from_array([{
    let _ = ();
34u8
}]))
})
};
  }
fn r#render_human(r#__sdf_p_278: &r#DiagnosticSet, r#__sdf_p_279: ::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<::std::string::String, ::std::string::String> {
    return (match &({
r#__sdf_fn_346(&(*r#__sdf_p_278), &r#__sdf_p_279)
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_280 = ::core::clone::Clone::clone(__sdf_payload);
{
r#__sdf_fn_369(&r#__sdf_local_280)
}
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_281 = ::core::clone::Clone::clone(__sdf_payload);
{
    let _ = ();
::core::result::Result::<::std::string::String, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_281)))
}
},
});
  }
fn r#render_json(r#__sdf_p_282: &r#DiagnosticSet, r#__sdf_p_283: ::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<::std::string::String, ::std::string::String> {
    return (match &({
r#__sdf_fn_359(&(*r#__sdf_p_282), &r#__sdf_p_283)
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_284 = ::core::clone::Clone::clone(__sdf_payload);
{
r#__sdf_fn_369(&r#__sdf_local_284)
}
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_285 = ::core::clone::Clone::clone(__sdf_payload);
{
    let _ = ();
::core::result::Result::<::std::string::String, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_285)))
}
},
});
  }
fn r#write_console(r#__sdf_p_286: ::std::string::String) -> () {
    let _ = {
    let _ = ();
r#__sdf_fn_657({
    let _ = ();
::core::convert::identity(r#__sdf_p_286)
})
};
    return ();
  }
fn r#__sdf_fn_377(r#__sdf_p_287: &r#__SdfType669, r#__sdf_p_288: &::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<r#__SdfType340, ::std::string::String> {
{
    {
    let _ = &(((*r#__sdf_p_287)).r#text);
(match &(((*r#__sdf_p_287)).r#text) {
::core::option::Option::Some(_) => {
    {
    }
    #[allow(unused_labels)]
    '__sdf_loop_613:     for __sdf_each_290 in ({
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_288)))
}).iter().cloned() {
    let r#__sdf_local_290 = __sdf_each_290;
    #[allow(unused_labels)]
    '__sdf_next_613: {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_614 = ::core::clone::Clone::clone(&((r#__sdf_local_290).0.r#source));
    let r#__sdf_local_615 = ::core::clone::Clone::clone(&(((*r#__sdf_p_287)).r#source));
    let _ = ();
(::core::convert::identity(r#__sdf_local_614) != ::core::convert::identity(r#__sdf_local_615))
}) {
    break '__sdf_next_613;
} else {
{
    let _ = ();
()
}
}
}
};
    let r#__sdf_local_291 = ::core::clone::Clone::clone(&(((*r#__sdf_p_287)).r#source));
    let r#__sdf_local_292 = ::core::clone::Clone::clone(&((r#__sdf_local_290).0.r#input));
    let r#__sdf_local_293 = ::core::clone::Clone::clone(&(((*r#__sdf_p_287)).r#start));
    let r#__sdf_local_294 = ::core::clone::Clone::clone(&(((*r#__sdf_p_287)).r#end));
    let r#__sdf_local_297 = (match &({
    let _ = ();
r#__sdf_fn_678(::core::clone::Clone::clone(&(r#__sdf_local_291)), ::core::clone::Clone::clone(&(r#__sdf_local_292)), ::core::clone::Clone::clone(&(r#__sdf_local_293)), {
    let _ = ();
::core::convert::identity(r#__sdf_local_294)
})
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_295 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_295))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_296 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<r#__SdfType340, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_296)))
};
},
});
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_616 = ::core::clone::Clone::clone(&((r#__sdf_local_297).r#bytes));
    let r#__sdf_local_617 = ::core::clone::Clone::clone(&(((*r#__sdf_p_287)).r#bytes));
    let _ = ();
(!__sdf_bytes_equal(::core::convert::identity(r#__sdf_local_616), ::core::convert::identity(r#__sdf_local_617)))
}) {
    return {
    let _ = ();
::core::result::Result::<r#__SdfType340, ::std::string::String>::Err({
    let _ = ();
String::from("source-snapshot-mismatch")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    #[allow(unused_mut)] let mut r#__sdf_local_298 = {
    let _ = ();
0u64
};
    {
    #[allow(unused_mut)] let mut r#__sdf_local_299 = {
    let _ = ();
0u64
};
    while {
    let r#__sdf_local_619 = ::core::clone::Clone::clone(&(r#__sdf_local_299));
    let r#__sdf_local_620 = ::core::clone::Clone::clone(&(r#__sdf_local_293));
    let _ = ();
(::core::convert::identity(r#__sdf_local_619) < ::core::convert::identity(r#__sdf_local_620))
} {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_621 = ::core::primitive::i32::try_from(__sdf_bytes_read(::core::clone::Clone::clone(&(r#__sdf_local_292)), ::core::clone::Clone::clone(&(r#__sdf_local_299)))).expect("integer conversion out of range");
    let r#__sdf_local_622 = {
    let _ = ();
10i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_621) == ::core::convert::identity(r#__sdf_local_622))
}) {
    let _ = {
    let r#__sdf_local_625 = {
    let r#__sdf_local_623 = ::core::clone::Clone::clone(&(r#__sdf_local_299));
    let r#__sdf_local_624 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_623)).checked_add(::core::convert::identity(r#__sdf_local_624)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_298 = ::core::convert::identity(r#__sdf_local_625);
::core::clone::Clone::clone(&(r#__sdf_local_298))
};
{
    let _ = ();
()
}
} else {
{
    let _ = ();
()
}
}
}
};
    r#__sdf_local_299 = (r#__sdf_local_299).checked_add(1u64).expect("SDF counter step");
    }
    }
    #[allow(unused_mut)] let mut r#__sdf_local_300 = {
    let _ = ();
::core::convert::identity(r#__sdf_local_293)
};
    while {
    let _ = ();
{
if ({
    let r#__sdf_local_627 = ::core::clone::Clone::clone(&(r#__sdf_local_300));
    let r#__sdf_local_628 = __sdf_bytes_len(::core::clone::Clone::clone(&(r#__sdf_local_292)));
    let _ = ();
(::core::convert::identity(r#__sdf_local_627) < ::core::convert::identity(r#__sdf_local_628))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_629 = ::core::primitive::i32::try_from(__sdf_bytes_read(::core::clone::Clone::clone(&(r#__sdf_local_292)), ::core::clone::Clone::clone(&(r#__sdf_local_300)))).expect("integer conversion out of range");
    let r#__sdf_local_630 = {
    let _ = ();
10i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_629) != ::core::convert::identity(r#__sdf_local_630))
}) {
    let _ = {
    let r#__sdf_local_633 = {
    let r#__sdf_local_631 = ::core::clone::Clone::clone(&(r#__sdf_local_300));
    let r#__sdf_local_632 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_631)).checked_add(::core::convert::identity(r#__sdf_local_632)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_300 = ::core::convert::identity(r#__sdf_local_633);
::core::clone::Clone::clone(&(r#__sdf_local_300))
};
{
    let _ = ();
true
}
} else {
{
    let _ = ();
false
}
}
}
}
} else {
{
    let _ = ();
false
}
}
}
} {
    }
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_634 = ::core::clone::Clone::clone(&(r#__sdf_local_300));
    let r#__sdf_local_635 = __sdf_bytes_len(::core::clone::Clone::clone(&(r#__sdf_local_292)));
    let _ = ();
(::core::convert::identity(r#__sdf_local_634) < ::core::convert::identity(r#__sdf_local_635))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_636 = ::core::clone::Clone::clone(&(r#__sdf_local_300));
    let r#__sdf_local_637 = ::core::clone::Clone::clone(&(r#__sdf_local_298));
    let _ = ();
(::core::convert::identity(r#__sdf_local_636) > ::core::convert::identity(r#__sdf_local_637))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_640 = ::core::primitive::i32::try_from(__sdf_bytes_read(::core::clone::Clone::clone(&(r#__sdf_local_292)), {
    let r#__sdf_local_638 = ::core::clone::Clone::clone(&(r#__sdf_local_300));
    let r#__sdf_local_639 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_638)).checked_sub(::core::convert::identity(r#__sdf_local_639)).expect("checked subtraction")
})).expect("integer conversion out of range");
    let r#__sdf_local_641 = {
    let _ = ();
13i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_640) == ::core::convert::identity(r#__sdf_local_641))
}) {
    let _ = {
    let r#__sdf_local_644 = {
    let r#__sdf_local_642 = ::core::clone::Clone::clone(&(r#__sdf_local_300));
    let r#__sdf_local_643 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_642)).checked_sub(::core::convert::identity(r#__sdf_local_643)).expect("checked subtraction")
};
    let _ = ();
    r#__sdf_local_300 = ::core::convert::identity(r#__sdf_local_644);
::core::clone::Clone::clone(&(r#__sdf_local_300))
};
{
    let _ = ();
()
}
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
}
}
};
    let r#__sdf_local_303 = (match &({
    let _ = ();
r#__sdf_fn_678({
    let _ = ();
::core::convert::identity(r#__sdf_local_291)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_local_292)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_local_298)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_local_300)
})
}) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_301 = ::core::clone::Clone::clone(__sdf_payload);
{
    let _ = ();
::core::option::Option::<r#__SdfType669>::Some(::core::clone::Clone::clone(&(r#__sdf_local_301)))
}
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_302 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<r#__SdfType340, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_302)))
};
},
});
    return {
    let _ = ();
::core::result::Result::<r#__SdfType340, ::std::string::String>::Ok({
    let r#__sdf_local_304 = {
r#__sdf_fn_378(&r#__sdf_local_297, &r#__sdf_local_303)
};
{
    let r#__sdf_local_645 = ::core::clone::Clone::clone(&((r#__sdf_local_304).r#__sdf_field_341));
    let r#__sdf_local_646 = ::core::clone::Clone::clone(&((r#__sdf_local_304).r#__sdf_field_342));
    let _ = ();
r#__SdfType340{r#__sdf_field_341: ::core::convert::identity(r#__sdf_local_645), r#__sdf_field_342: ::core::convert::identity(r#__sdf_local_646)}
}
})
};
    }
    }
    return {
    let _ = ();
::core::result::Result::<r#__SdfType340, ::std::string::String>::Ok({
    let r#__sdf_local_305 = {
    let __sdf_arg_490_1 = {
    let _ = ();
::core::option::Option::<r#__SdfType669>::None
};
r#__sdf_fn_378(&(*r#__sdf_p_287), &(__sdf_arg_490_1))
};
{
    let r#__sdf_local_647 = ::core::clone::Clone::clone(&((r#__sdf_local_305).r#__sdf_field_341));
    let r#__sdf_local_648 = ::core::clone::Clone::clone(&((r#__sdf_local_305).r#__sdf_field_342));
    let _ = ();
r#__SdfType340{r#__sdf_field_341: ::core::convert::identity(r#__sdf_local_647), r#__sdf_field_342: ::core::convert::identity(r#__sdf_local_648)}
}
})
};
},
::core::option::Option::None => {
    {
    return {
    let _ = ();
::core::result::Result::<r#__SdfType340, ::std::string::String>::Ok({
    let r#__sdf_local_306 = {
    let __sdf_arg_521_1 = {
    let _ = ();
::core::option::Option::<r#__SdfType669>::None
};
r#__sdf_fn_378(&(*r#__sdf_p_287), &(__sdf_arg_521_1))
};
{
    let r#__sdf_local_649 = ::core::clone::Clone::clone(&((r#__sdf_local_306).r#__sdf_field_341));
    let r#__sdf_local_650 = ::core::clone::Clone::clone(&((r#__sdf_local_306).r#__sdf_field_342));
    let _ = ();
r#__SdfType340{r#__sdf_field_341: ::core::convert::identity(r#__sdf_local_649), r#__sdf_field_342: ::core::convert::identity(r#__sdf_local_650)}
}
})
};
    }
},
})
    }
}
  }
fn r#__sdf_fn_378(r#__sdf_p_307: &r#__SdfType669, r#__sdf_p_308: &::core::option::Option<r#__SdfType669>) -> r#__SdfType340 {
    #[allow(unused_mut, unused_assignments)]
    let mut r#__sdf_local_309: ::core::option::Option<r#__SdfType669> = ::core::option::Option::None;
    #[allow(unused_mut)] let mut r#__sdf_local_310 = {
    let _ = ();
::core::option::Option::<r#__SdfType669>::None
};
    let _ = {
    let r#__sdf_local_652 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_307)))
};
    let _ = ();
    r#__sdf_local_309 = ::core::option::Option::Some(::core::convert::identity(r#__sdf_local_652));
::core::clone::Clone::clone(&((*r#__sdf_local_309.as_ref().expect("uninitialized value slot"))))
};
    let _ = {
    let r#__sdf_local_653 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_308)))
};
    let _ = ();
    r#__sdf_local_310 = ::core::convert::identity(r#__sdf_local_653);
::core::clone::Clone::clone(&(r#__sdf_local_310))
};
    return {
    let r#__sdf_local_654 = {
    let _ = ();
r#__sdf_local_309.take().expect("uninitialized value slot")
};
    let r#__sdf_local_655 = {
    let _ = ();
::core::convert::identity(r#__sdf_local_310)
};
    let _ = ();
r#__SdfType340{r#__sdf_field_341: ::core::convert::identity(r#__sdf_local_654), r#__sdf_field_342: ::core::convert::identity(r#__sdf_local_655)}
};
  }
fn r#__sdf_fn_657(r#__sdf_p_656: ::std::string::String) -> () {
    println!("{}", ::core::clone::Clone::clone(&(r#__sdf_p_656)));
    return ();
  }
fn r#__sdf_fn_664(r#__sdf_p_658: ::std::string::String, r#__sdf_p_659: ::core::primitive::u64) -> ::core::result::Result<__SdfBytes, r#__SdfType7> {
    return r#__sdf_fn_16(::core::clone::Clone::clone(&(r#__sdf_p_658)), ::core::clone::Clone::clone(&(r#__sdf_p_659)));
  }
fn r#__sdf_fn_665(r#__sdf_p_660: __SdfBytes, r#__sdf_p_661: ::core::primitive::u64) -> ::core::result::Result<::std::string::String, r#__SdfType7> {
    return r#__sdf_fn_13(::core::clone::Clone::clone(&(r#__sdf_p_660)), ::core::clone::Clone::clone(&(r#__sdf_p_661)));
  }
fn r#__sdf_fn_666(r#__sdf_p_662: __SdfBytes, r#__sdf_p_663: __SdfBytes) -> __SdfBytes {
    return __sdf_bytes_concat(::core::clone::Clone::clone(&(r#__sdf_p_662)), ::core::clone::Clone::clone(&(r#__sdf_p_663)));
  }
fn r#__sdf_fn_678(r#__sdf_p_717: ::std::string::String, r#__sdf_p_718: __SdfBytes, r#__sdf_p_719: ::core::primitive::u64, r#__sdf_p_720: ::core::primitive::u64) -> ::core::result::Result<r#__SdfType669, ::std::string::String> {
    return (::r#provenance::r#__sdf_native_record_call_119(r#__sdf_p_717, __sdf_publish_retained(r#__sdf_p_718), r#__sdf_p_719, r#__sdf_p_720)).map(|__sdf_item| __sdf_into_669(__sdf_item)).map_err(|__sdf_item| __sdf_item);
  }
include!("byte_text_provider.rs");
pub use ::chirp_retained_bytes::RetainedBytes as SdfBytes;
#[allow(dead_code)]
fn __sdf_admit_retained(value: SdfBytes) -> __SdfBytes { value }
#[allow(dead_code)]
fn __sdf_publish_retained(value: __SdfBytes) -> SdfBytes { value }
pub mod __sdf_public {
#[allow(unused_imports)]
use super::{__sdf_bytes_from_vec, __sdf_bytes_into_vec, __sdf_f32, __sdf_f64, __sdf_seq_from_vec, __sdf_seq_into_vec, __SdfBytes, __SdfOwner, __SdfOutput, __SdfSequence};
#[allow(unused_imports)]
use super::{__sdf_admit_retained, __sdf_publish_retained};
#[doc(hidden)]
pub fn __sdf_record_init_311_312(mut value: __sdf_loan_record_311, replacement: ::std::string::String) -> __sdf_loan_record_311 { value.0.r#name = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_311_313(mut value: __sdf_loan_record_311, replacement: ::std::string::String) -> __sdf_loan_record_311 { value.0.r#value = replacement; value }
#[doc(hidden)]
pub use super::r#MessageArg as r#__sdf_loan_record_311;
#[doc(hidden)]
pub fn __sdf_record_init_314_315(mut value: __sdf_loan_record_314, replacement: ::std::string::String) -> __sdf_loan_record_314 { value.0.r#fallback = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_314_316(mut value: __sdf_loan_record_314, replacement: ::core::option::Option<::std::string::String>) -> __sdf_loan_record_314 { value.0.r#key = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_314_317(mut value: __sdf_loan_record_314, replacement: ::std::vec::Vec<crate::__sdf_model::r#MessageArg>) -> __sdf_loan_record_314 { value.0.r#arguments = replacement; value }
#[doc(hidden)]
pub use super::r#Message as r#__sdf_loan_record_314;
#[doc(hidden)]
pub fn __sdf_record_init_318_320(mut value: __sdf_loan_record_318, replacement: ::core::option::Option<crate::__sdf_model::r#Message>) -> __sdf_loan_record_318 { value.0.r#message = replacement; value }
#[doc(hidden)]
pub use super::r#Label as r#__sdf_loan_record_318;
#[doc(hidden)]
pub fn __sdf_record_init_321_323(mut value: __sdf_loan_record_321, replacement: ::std::string::String) -> __sdf_loan_record_321 { value.0.r#replacement = replacement; value }
#[doc(hidden)]
pub use super::r#TextEdit as r#__sdf_loan_record_321;
#[doc(hidden)]
pub fn __sdf_record_init_324_325(mut value: __sdf_loan_record_324, replacement: crate::__sdf_model::r#Message) -> __sdf_loan_record_324 { value.0.r#message = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_borrow_324_325(record_value: &__sdf_loan_record_324) -> &crate::__sdf_model::r#Message { &record_value.0.r#message }
#[doc(hidden)]
pub fn __sdf_record_init_324_326(mut value: __sdf_loan_record_324, replacement: ::std::vec::Vec<crate::__sdf_model::r#TextEdit>) -> __sdf_loan_record_324 { value.0.r#edits = replacement; value }
#[doc(hidden)]
pub use super::r#SuggestedFix as r#__sdf_loan_record_324;
#[doc(hidden)]
pub fn __sdf_record_init_327_328(mut value: __sdf_loan_record_327, replacement: ::std::string::String) -> __sdf_loan_record_327 { value.0.r#severity = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_327_329(mut value: __sdf_loan_record_327, replacement: ::core::option::Option<::std::string::String>) -> __sdf_loan_record_327 { value.0.r#code = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_327_330(mut value: __sdf_loan_record_327, replacement: crate::__sdf_model::r#Message) -> __sdf_loan_record_327 { value.0.r#message = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_borrow_327_330(record_value: &__sdf_loan_record_327) -> &crate::__sdf_model::r#Message { &record_value.0.r#message }
#[doc(hidden)]
pub fn __sdf_record_init_327_332(mut value: __sdf_loan_record_327, replacement: ::std::vec::Vec<crate::__sdf_model::r#Label>) -> __sdf_loan_record_327 { value.0.r#labels = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_327_333(mut value: __sdf_loan_record_327, replacement: ::std::vec::Vec<crate::__sdf_model::r#Message>) -> __sdf_loan_record_327 { value.0.r#notes = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_327_334(mut value: __sdf_loan_record_327, replacement: ::std::vec::Vec<crate::__sdf_model::r#SuggestedFix>) -> __sdf_loan_record_327 { value.0.r#fixes = replacement; value }
#[doc(hidden)]
pub use super::r#Diagnostic as r#__sdf_loan_record_327;
#[doc(hidden)]
pub fn __sdf_record_init_335_336(mut value: __sdf_loan_record_335, replacement: ::std::vec::Vec<crate::__sdf_model::r#Diagnostic>) -> __sdf_loan_record_335 { value.0.r#diagnostics = replacement; value }
#[doc(hidden)]
pub use super::r#DiagnosticSet as r#__sdf_loan_record_335;
#[doc(hidden)]
pub fn __sdf_record_init_337_338(mut value: __sdf_loan_record_337, replacement: ::std::string::String) -> __sdf_loan_record_337 { value.0.r#source = replacement; value }
#[doc(hidden)]
pub use super::r#SourceSnapshot as r#__sdf_loan_record_337;
#[doc(hidden)]
pub use super::r#make_MessageArg as r#__sdf_native_record_call_360;
#[doc(hidden)]
pub use super::r#make_Message as r#__sdf_native_record_call_361;
#[doc(hidden)]
pub use super::r#make_Label as r#__sdf_native_record_call_362;
#[doc(hidden)]
pub use super::r#make_TextEdit as r#__sdf_native_record_call_363;
#[doc(hidden)]
pub use super::r#make_SuggestedFix as r#__sdf_native_record_call_364;
#[doc(hidden)]
pub use super::r#make_Diagnostic as r#__sdf_native_record_call_365;
#[doc(hidden)]
pub use super::r#make_DiagnosticSet as r#__sdf_native_record_call_366;
#[doc(hidden)]
pub use super::r#make_SourceSnapshot as r#__sdf_native_record_call_367;
#[doc(hidden)]
pub fn r#__sdf_native_record_call_374(arg_278: r#DiagnosticSet, arg_279: ::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<::std::string::String, ::std::string::String> { (super::r#render_human(&(__sdf_into_335(arg_278)), arg_279)).map(|__sdf_item| __sdf_item).map_err(|__sdf_item| __sdf_item) }
#[doc(hidden)]
pub fn r#__sdf_native_record_call_375(arg_282: r#DiagnosticSet, arg_283: ::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<::std::string::String, ::std::string::String> { (super::r#render_json(&(__sdf_into_335(arg_282)), arg_283)).map(|__sdf_item| __sdf_item).map_err(|__sdf_item| __sdf_item) }
mod __sdf_byte_native {
    use super::super::{__sdf_bytes_range, __SdfOwner};

    pub struct ByteStorageOwner { pub(super) raw: __SdfOwner<Vec<u8>> }
    impl ByteStorageOwner {
        pub fn from_vec(bytes: Vec<u8>) -> Self { Self::with_release(bytes, drop) }
        pub fn with_release(bytes: Vec<u8>, release: fn(Vec<u8>)) -> Self {
            Self { raw: __SdfOwner::new(bytes, release) }
        }
        pub fn into_vec(self) -> Vec<u8> { self.raw.take() }
        pub fn read(&self) -> ByteInput<'_> { ByteInput::from_slice(self.raw.as_slice()) }
        pub fn write(&mut self) -> ByteLoan<'_> { ByteLoan { raw: self.raw.as_mut_slice() } }
    }

    #[derive(Clone)]
    pub struct ByteInput<'a> { pub(super) raw: &'a [u8] }
    impl<'a> ByteInput<'a> {
        pub fn from_slice(raw: &'a [u8]) -> Self { Self { raw } }
        pub fn len(&self) -> u64 { self.raw.len() as u64 }
        pub fn is_empty(&self) -> bool { self.raw.is_empty() }
        pub fn slice(&self, offset: u64, length: u64) -> Self {
            Self { raw: &self.raw[__sdf_bytes_range(self.raw.len(), offset, length)] }
        }
        pub fn with_slice<R>(&self, read: impl FnOnce(&[u8]) -> R) -> R { read(self.raw) }
    }

    pub struct ByteLoan<'a> { pub(super) raw: &'a mut [u8] }
    impl ByteLoan<'_> {
        pub fn len(&self) -> u64 { self.raw.len() as u64 }
        pub fn is_empty(&self) -> bool { self.raw.is_empty() }
        pub fn read(&self) -> ByteInput<'_> { ByteInput::from_slice(self.raw) }
        pub fn reborrow(&mut self) -> ByteLoan<'_> { ByteLoan { raw: self.raw } }
        pub fn slice(&mut self, offset: u64, length: u64) -> ByteLoan<'_> {
            let range = __sdf_bytes_range(self.raw.len(), offset, length);
            ByteLoan { raw: &mut self.raw[range] }
        }
        pub fn split_at(self, offset: u64) -> (Self, Self) {
            let at = __sdf_bytes_range(self.raw.len(), offset, 0).start;
            let (left, right) = self.raw.split_at_mut(at);
            (Self { raw: left }, Self { raw: right })
        }
        pub fn with_mut_slice<R>(&mut self, write: impl FnOnce(&mut [u8]) -> R) -> R { write(self.raw) }
    }

    pub trait ByteValue {
        type Raw;
        fn encode(self) -> Self::Raw;
        fn decode(raw: Self::Raw) -> Self;
    }
    impl ByteValue for ByteStorageOwner {
        type Raw = __SdfOwner<Vec<u8>>;
        fn encode(self) -> Self::Raw { self.raw }
        fn decode(raw: Self::Raw) -> Self { Self { raw } }
    }
    macro_rules! unchanged {
        ($($ty:ty),* $(,)?) => { $(impl ByteValue for $ty {
            type Raw = Self;
            fn encode(self) -> Self { self }
            fn decode(raw: Self) -> Self { raw }
        })* };
    }
    unchanged!((), bool, char, String, u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, f32, f64);
    impl<T: ByteValue> ByteValue for Option<T> {
        type Raw = Option<T::Raw>;
        fn encode(self) -> Self::Raw { self.map(T::encode) }
        fn decode(raw: Self::Raw) -> Self { raw.map(T::decode) }
    }
    impl<T: ByteValue> ByteValue for Vec<T> {
        type Raw = Vec<T::Raw>;
        fn encode(self) -> Self::Raw { self.into_iter().map(T::encode).collect() }
        fn decode(raw: Self::Raw) -> Self { raw.into_iter().map(T::decode).collect() }
    }
    impl<T: ByteValue, E: ByteValue> ByteValue for Result<T, E> {
        type Raw = Result<T::Raw, E::Raw>;
        fn encode(self) -> Self::Raw { self.map(T::encode).map_err(E::encode) }
        fn decode(raw: Self::Raw) -> Self { raw.map(T::decode).map_err(E::decode) }
    }

    pub struct ByteSlot<T: ByteValue> { raw: Option<T::Raw> }
    pub struct ByteSlotInput<'a, T: ByteValue> { pub(super) raw: &'a T::Raw }
    pub struct ByteSlotLoan<'a, T: ByteValue> {
        #[allow(dead_code)]
        pub(super) raw: &'a mut T::Raw,
    }
    pub struct ByteSlotOutput<'a, T: ByteValue> {
        #[allow(dead_code)]
        pub(super) raw: &'a mut Option<T::Raw>,
    }
    impl<T: ByteValue> ByteSlot<T> {
        pub fn empty() -> Self { Self { raw: None } }
        pub fn new(value: T) -> Self { Self { raw: Some(value.encode()) } }
        pub fn take(mut self) -> Option<T> { self.raw.take().map(T::decode) }
        pub fn is_initialized(&self) -> bool { self.raw.is_some() }
        pub fn input(&self) -> ByteSlotInput<'_, T> {
            ByteSlotInput { raw: self.raw.as_ref().expect("byte slot not initialized") }
        }
        pub fn loan(&mut self) -> ByteSlotLoan<'_, T> {
            ByteSlotLoan { raw: self.raw.as_mut().expect("byte slot not initialized") }
        }
        pub fn output(&mut self) -> ByteSlotOutput<'_, T> { ByteSlotOutput { raw: &mut self.raw } }
    }
    impl ByteSlotInput<'_, ByteStorageOwner> {
        pub fn bytes(&self) -> ByteInput<'_> { ByteInput::from_slice(self.raw.as_slice()) }
    }
}
pub use __sdf_byte_native::{ByteInput, ByteLoan, ByteStorageOwner, ByteSlot, ByteSlotInput, ByteSlotLoan, ByteSlotOutput};pub use super::SdfBytes as RetainedBytes;
#[allow(unused_imports)]
use super::{__sdf_into_669,__sdf_from_669};
#[allow(unused_imports)]
use super::{__sdf_into_672,__sdf_from_672};
#[allow(unused_imports)]
use super::{__sdf_into_670,__sdf_from_670};
#[allow(unused_imports)]
use super::{__sdf_into_667,__sdf_from_667};
#[allow(unused_imports)]
use super::{__sdf_into_668,__sdf_from_668};
#[allow(unused_imports)]
use super::{__sdf_into_671,__sdf_from_671};
pub use super::r#MessageArg;
#[allow(non_snake_case)]
impl r#MessageArg {
pub fn r#get_name(&self) -> &::std::string::String { &self.0.r#name }
pub fn r#get_value(&self) -> &::std::string::String { &self.0.r#value }
}
impl ::core::cmp::PartialEq for r#MessageArg { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#name == other.0.r#name && self.0.r#value == other.0.r#value } }
impl ::core::cmp::Eq for r#MessageArg {}
impl ::core::fmt::Debug for r#MessageArg { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("MessageArg").field("name", &self.0.r#name).field("value", &self.0.r#value).finish() } }
pub(super) fn __sdf_into_311(value: r#MessageArg) -> super::r#MessageArg { value }
pub(super) fn __sdf_from_311(value: super::r#MessageArg) -> r#MessageArg { value }
pub use super::r#Message;
#[allow(non_snake_case)]
impl r#Message {
pub fn r#get_fallback(&self) -> &::std::string::String { &self.0.r#fallback }
pub fn r#get_key(&self) -> &::core::option::Option<::std::string::String> { &self.0.r#key }
pub fn r#get_arguments(&self) -> &::std::vec::Vec<r#MessageArg> { &self.0.r#arguments }
}
impl ::core::cmp::PartialEq for r#Message { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#fallback == other.0.r#fallback && self.0.r#key == other.0.r#key && self.0.r#arguments == other.0.r#arguments } }
impl ::core::cmp::Eq for r#Message {}
impl ::core::fmt::Debug for r#Message { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("Message").field("fallback", &self.0.r#fallback).field("key", &self.0.r#key).field("arguments", &self.0.r#arguments).finish() } }
pub(super) fn __sdf_into_314(value: r#Message) -> super::r#Message { value }
pub(super) fn __sdf_from_314(value: super::r#Message) -> r#Message { value }
pub use super::r#Label;
#[allow(non_snake_case)]
impl r#Label {
pub fn r#get_location(&self) -> &::r#provenance::r#__sdf_loan_record_99 { &self.0.r#location }
pub fn r#get_message(&self) -> &::core::option::Option<r#Message> { &self.0.r#message }
}
impl ::core::cmp::PartialEq for r#Label { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#location == other.0.r#location && self.0.r#message == other.0.r#message } }
impl ::core::cmp::Eq for r#Label {}
impl ::core::fmt::Debug for r#Label { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("Label").field("location", &self.0.r#location).field("message", &self.0.r#message).finish() } }
pub(super) fn __sdf_into_318(value: r#Label) -> super::r#Label { value }
pub(super) fn __sdf_from_318(value: super::r#Label) -> r#Label { value }
pub use super::r#TextEdit;
#[allow(non_snake_case)]
impl r#TextEdit {
pub fn r#get_location(&self) -> &::r#provenance::r#__sdf_loan_record_99 { &self.0.r#location }
pub fn r#get_replacement(&self) -> &::std::string::String { &self.0.r#replacement }
}
impl ::core::cmp::PartialEq for r#TextEdit { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#location == other.0.r#location && self.0.r#replacement == other.0.r#replacement } }
impl ::core::cmp::Eq for r#TextEdit {}
impl ::core::fmt::Debug for r#TextEdit { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("TextEdit").field("location", &self.0.r#location).field("replacement", &self.0.r#replacement).finish() } }
pub(super) fn __sdf_into_321(value: r#TextEdit) -> super::r#TextEdit { value }
pub(super) fn __sdf_from_321(value: super::r#TextEdit) -> r#TextEdit { value }
pub use super::r#SuggestedFix;
#[allow(non_snake_case)]
impl r#SuggestedFix {
pub fn r#get_message(&self) -> &r#Message { &self.0.r#message }
pub fn r#get_edits(&self) -> &::std::vec::Vec<r#TextEdit> { &self.0.r#edits }
}
impl ::core::cmp::PartialEq for r#SuggestedFix { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#message == other.0.r#message && self.0.r#edits == other.0.r#edits } }
impl ::core::cmp::Eq for r#SuggestedFix {}
impl ::core::fmt::Debug for r#SuggestedFix { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("SuggestedFix").field("message", &self.0.r#message).field("edits", &self.0.r#edits).finish() } }
pub(super) fn __sdf_into_324(value: r#SuggestedFix) -> super::r#SuggestedFix { value }
pub(super) fn __sdf_from_324(value: super::r#SuggestedFix) -> r#SuggestedFix { value }
pub use super::r#Diagnostic;
#[allow(non_snake_case)]
impl r#Diagnostic {
pub fn r#get_severity(&self) -> &::std::string::String { &self.0.r#severity }
pub fn r#get_code(&self) -> &::core::option::Option<::std::string::String> { &self.0.r#code }
pub fn r#get_message(&self) -> &r#Message { &self.0.r#message }
pub fn r#get_primary(&self) -> &::core::option::Option<::r#provenance::r#__sdf_loan_record_99> { &self.0.r#primary }
pub fn r#get_labels(&self) -> &::std::vec::Vec<r#Label> { &self.0.r#labels }
pub fn r#get_notes(&self) -> &::std::vec::Vec<r#Message> { &self.0.r#notes }
pub fn r#get_fixes(&self) -> &::std::vec::Vec<r#SuggestedFix> { &self.0.r#fixes }
}
impl ::core::cmp::PartialEq for r#Diagnostic { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#severity == other.0.r#severity && self.0.r#code == other.0.r#code && self.0.r#message == other.0.r#message && self.0.r#primary == other.0.r#primary && self.0.r#labels == other.0.r#labels && self.0.r#notes == other.0.r#notes && self.0.r#fixes == other.0.r#fixes } }
impl ::core::cmp::Eq for r#Diagnostic {}
impl ::core::fmt::Debug for r#Diagnostic { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("Diagnostic").field("severity", &self.0.r#severity).field("code", &self.0.r#code).field("message", &self.0.r#message).field("primary", &self.0.r#primary).field("labels", &self.0.r#labels).field("notes", &self.0.r#notes).field("fixes", &self.0.r#fixes).finish() } }
pub(super) fn __sdf_into_327(value: r#Diagnostic) -> super::r#Diagnostic { value }
pub(super) fn __sdf_from_327(value: super::r#Diagnostic) -> r#Diagnostic { value }
pub use super::r#DiagnosticSet;
#[allow(non_snake_case)]
impl r#DiagnosticSet {
pub fn r#get_diagnostics(&self) -> &::std::vec::Vec<r#Diagnostic> { &self.0.r#diagnostics }
}
impl ::core::cmp::PartialEq for r#DiagnosticSet { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#diagnostics == other.0.r#diagnostics } }
impl ::core::cmp::Eq for r#DiagnosticSet {}
impl ::core::fmt::Debug for r#DiagnosticSet { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("DiagnosticSet").field("diagnostics", &self.0.r#diagnostics).finish() } }
pub(super) fn __sdf_into_335(value: r#DiagnosticSet) -> super::r#DiagnosticSet { value }
pub(super) fn __sdf_from_335(value: super::r#DiagnosticSet) -> r#DiagnosticSet { value }
pub use super::r#SourceSnapshot;
#[allow(non_snake_case)]
impl r#SourceSnapshot {
pub fn r#get_source(&self) -> &::std::string::String { &self.0.r#source }
pub fn r#get_input(&self) -> &RetainedBytes { &self.0.r#input }
}
impl ::core::cmp::PartialEq for r#SourceSnapshot { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#source == other.0.r#source && self.0.r#input == other.0.r#input } }
impl ::core::cmp::Eq for r#SourceSnapshot {}
impl ::core::fmt::Debug for r#SourceSnapshot { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("SourceSnapshot").field("source", &self.0.r#source).field("input", &self.0.r#input).finish() } }
pub(super) fn __sdf_into_337(value: r#SourceSnapshot) -> super::r#SourceSnapshot { value }
pub(super) fn __sdf_from_337(value: super::r#SourceSnapshot) -> r#SourceSnapshot { value }
pub fn r#make_MessageArg(arg_237: ::std::string::String, arg_238: ::std::string::String) -> r#MessageArg { __sdf_from_311(super::r#make_MessageArg(arg_237, arg_238)) }
pub fn r#make_Message(arg_239: ::std::string::String, arg_240: ::core::option::Option<::std::string::String>, arg_241: ::std::vec::Vec<r#MessageArg>) -> r#Message { __sdf_from_314(super::r#make_Message(arg_239, (arg_240).map(|__sdf_item| __sdf_item), arg_241)) }
pub fn r#make_Label(arg_242: ::r#provenance::r#__sdf_loan_record_99, arg_243: ::core::option::Option<r#Message>) -> r#Label { __sdf_from_318(super::r#make_Label(__sdf_into_669(arg_242), (arg_243).map(|__sdf_item| __sdf_into_314(__sdf_item)))) }
pub fn r#make_TextEdit(arg_244: ::r#provenance::r#__sdf_loan_record_99, arg_245: ::std::string::String) -> r#TextEdit { __sdf_from_321(super::r#make_TextEdit(__sdf_into_669(arg_244), arg_245)) }
pub fn r#make_SuggestedFix(arg_246: r#Message, arg_247: ::std::vec::Vec<r#TextEdit>) -> r#SuggestedFix { __sdf_from_324(super::r#make_SuggestedFix(__sdf_into_314(arg_246), arg_247)) }
pub fn r#make_Diagnostic(arg_248: ::std::string::String, arg_249: ::core::option::Option<::std::string::String>, arg_250: r#Message, arg_251: ::core::option::Option<::r#provenance::r#__sdf_loan_record_99>, arg_252: ::std::vec::Vec<r#Label>, arg_253: ::std::vec::Vec<r#Message>, arg_254: ::std::vec::Vec<r#SuggestedFix>) -> r#Diagnostic { __sdf_from_327(super::r#make_Diagnostic(arg_248, (arg_249).map(|__sdf_item| __sdf_item), __sdf_into_314(arg_250), (arg_251).map(|__sdf_item| __sdf_into_669(__sdf_item)), arg_252, arg_253, arg_254)) }
pub fn r#make_DiagnosticSet(arg_255: ::std::vec::Vec<r#Diagnostic>) -> r#DiagnosticSet { __sdf_from_335(super::r#make_DiagnosticSet(arg_255)) }
pub fn r#make_SourceSnapshot(arg_256: ::std::string::String, arg_257: RetainedBytes) -> r#SourceSnapshot { __sdf_from_337(super::r#make_SourceSnapshot(arg_256, __sdf_admit_retained(arg_257))) }
pub fn r#render_human(arg_278: r#DiagnosticSet, arg_279: ::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<::std::string::String, ::std::string::String> { (super::r#render_human(&(__sdf_into_335(arg_278)), arg_279)).map(|__sdf_item| __sdf_item).map_err(|__sdf_item| __sdf_item) }
pub fn r#render_json(arg_282: r#DiagnosticSet, arg_283: ::std::vec::Vec<r#SourceSnapshot>) -> ::core::result::Result<::std::string::String, ::std::string::String> { (super::r#render_json(&(__sdf_into_335(arg_282)), arg_283)).map(|__sdf_item| __sdf_item).map_err(|__sdf_item| __sdf_item) }
pub fn r#write_console(arg_286: ::std::string::String) -> () { super::r#write_console(arg_286) }
}
}
pub use __sdf_model::__sdf_public::*;
