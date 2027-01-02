#![allow(unused_braces, non_snake_case, non_camel_case_types, dead_code, unused_imports, unused_parens, unreachable_code, unused_variables, unused_mut, unused_labels, unused_assignments)]

#[cfg(not(panic = "unwind"))] compile_error!("Rust profile requires panic=unwind");

use provenance_runtime::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit {pub MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit9_requested: u64,
pub MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit7_maximum: u64,
}impl SdfDepth for SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit { fn sdf_depth(&self)->u64 { [0u64,self.MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit9_requested.sdf_depth(),self.MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit7_maximum.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset {pub MM2_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset13_byte_5foffset: u64,
}impl SdfDepth for SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset { fn sdf_depth(&self)->u64 { [0u64,self.MM2_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset13_byte_5foffset.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure {MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit(SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit),
MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8(SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset),
}impl SdfDepth for SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure { fn sdf_depth(&self)->u64 { match self { Self::MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit(v)=>v.sdf_depth(),Self::MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8(v)=>v.sdf_depth(), } } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure {MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator(SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset),
MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul(SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset),
MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text(SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure),
MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit(SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit),
}impl SdfDepth for SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure { fn sdf_depth(&self)->u64 { match self { Self::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator(v)=>v.sdf_depth(),Self::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul(v)=>v.sdf_depth(),Self::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text(v)=>v.sdf_depth(),Self::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit(v)=>v.sdf_depth(), } } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg {pub MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg4_name: ::std::string::String,
pub MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg5_value: ::std::string::String,
}impl SdfDepth for SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg { fn sdf_depth(&self)->u64 { [0u64,self.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg4_name.sdf_depth(),self.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg5_value.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message {pub MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback: ::std::string::String,
pub MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message3_key: ::std::option::Option<::std::string::String>,
pub MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message9_arguments: ::std::vec::Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg>,
}impl SdfDepth for SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message { fn sdf_depth(&self)->u64 { [0u64,self.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback.sdf_depth(),self.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message3_key.sdf_depth(),self.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message9_arguments.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label {pub MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label8_location: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,
pub MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label7_message: ::std::option::Option<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,
}impl SdfDepth for SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label { fn sdf_depth(&self)->u64 { [0u64,self.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label8_location.sdf_depth(),self.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label7_message.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit {pub MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit8_location: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,
pub MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit11_replacement: ::std::string::String,
}impl SdfDepth for SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit { fn sdf_depth(&self)->u64 { [0u64,self.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit8_location.sdf_depth(),self.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit11_replacement.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix {pub MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix7_message: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,
pub MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix5_edits: ::std::vec::Vec<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit>,
}impl SdfDepth for SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix { fn sdf_depth(&self)->u64 { [0u64,self.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix7_message.sdf_depth(),self.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix5_edits.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic {pub MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic8_severity: ::std::string::String,
pub MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic4_code: ::std::option::Option<::std::string::String>,
pub MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_message: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,
pub MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_primary: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>,
pub MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic6_labels: ::std::vec::Vec<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label>,
pub MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_notes: ::std::vec::Vec<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,
pub MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_fixes: ::std::vec::Vec<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix>,
}impl SdfDepth for SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic { fn sdf_depth(&self)->u64 { [0u64,self.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic8_severity.sdf_depth(),self.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic4_code.sdf_depth(),self.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_message.sdf_depth(),self.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_primary.sdf_depth(),self.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic6_labels.sdf_depth(),self.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_notes.sdf_depth(),self.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_fixes.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet {pub MM2_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet11_diagnostics: ::std::vec::Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic>,
}impl SdfDepth for SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet { fn sdf_depth(&self)->u64 { [0u64,self.MM2_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet11_diagnostics.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot {pub MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot6_source: ::std::string::String,
pub MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot5_input: SdfBytes,
}impl SdfDepth for SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot { fn sdf_depth(&self)->u64 { [0u64,self.MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot6_source.sdf_depth(),self.MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot5_input.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 {pub MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,
pub MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_74: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>,
}impl SdfDepth for SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 { fn sdf_depth(&self)->u64 { [0u64,self.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73.sdf_depth(),self.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_74.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string {pub MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_value: ::std::string::String,
pub MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult8_consumed: u64,
}impl SdfDepth for SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string { fn sdf_depth(&self)->u64 { [0u64,self.MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_value.sdf_depth(),self.MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult8_consumed.sdf_depth()].into_iter().max().unwrap() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes {pub MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_value: SdfBytes,
pub MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult8_consumed: u64,
}impl SdfDepth for SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes { fn sdf_depth(&self)->u64 { [0u64,self.MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_value.sdf_depth(),self.MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult8_consumed.sdf_depth()].into_iter().max().unwrap() } }


pub fn SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(v18: u64,v19: u64) -> SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit {{{{let sdf_tmp_0: SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit = SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit {MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit9_requested: ::std::clone::Clone::clone(&(v18)),MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit7_maximum: ::std::clone::Clone::clone(&(v19)),}; sdf_tmp_0}}}}

pub fn SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(v21: u64,v22: u64) -> SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure {{{{let sdf_tmp_1: SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure = {let sdf_tmp_0: SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit = SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit {MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit9_requested: ::std::clone::Clone::clone(&(v21)),MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit7_maximum: ::std::clone::Clone::clone(&(v22)),};
SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure::MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit(sdf_tmp_0)}; sdf_tmp_1}}}}

pub fn SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(v24: u64) -> SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure {{{{let sdf_tmp_1: SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure = {let sdf_tmp_0: SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset = SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset {MM2_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset13_byte_5foffset: ::std::clone::Clone::clone(&(v24)),};
SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure::MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8(sdf_tmp_0)}; sdf_tmp_1}}}}

pub fn SdfFF1_36_E3_17_sdf_2ebyte_5ftext1_18_snapshot(v25: SdfView<'_, ::std::vec::Vec<u8>>,v26: u64) -> ::std::result::Result<SdfBytes,SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit> {{sdf_with_loans(&[v25.clone()],|sdf_loans|{let mut sdf_loans=sdf_loans.into_iter();sdf_bt_snapshot(sdf_loans.next().unwrap().shared(),v26)})}}

pub fn SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(v28: SdfBytes,v29: u64) -> ::std::result::Result<::std::string::String,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> {{sdf_bt_decode(v28,v29)}}

pub fn SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(v31: ::std::string::String,v32: u64) -> ::std::result::Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> {{sdf_bt_encode(v31,v32)}}

pub fn SdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstring(v35: SdfBytes,v36: u64)->::std::result::Result<SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure>{SdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstring_sdf_shared(&v35,v36)}


 fn SdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstring_sdf_shared(v35: &SdfBytes,v36: u64) -> ::std::result::Result<SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure> {{{let v37: u64 = v35.len();let mut v38: u64 = 0u64;'sdf_loop_39: loop {let sdf_tmp_27: bool = {let sdf_tmp_6: bool = {let sdf_tmp_2: bool = {let sdf_tmp_0: u64 = ::std::clone::Clone::clone(&(v38));
let sdf_tmp_1: u64 = ::std::clone::Clone::clone(&(v37));
sdf_tmp_0 < sdf_tmp_1};
if sdf_tmp_2 {{let sdf_tmp_5: bool = {let sdf_tmp_3: u64 = ::std::clone::Clone::clone(&(v38));
let sdf_tmp_4: u64 = ::std::clone::Clone::clone(&(v36));
sdf_tmp_3 <= sdf_tmp_4}; sdf_tmp_5}} else {false}}; sdf_tmp_6}; if !sdf_tmp_27 {break 'sdf_loop_39;}{let _ = {let sdf_tmp_24: () = {let sdf_tmp_10: bool = {let sdf_tmp_8: u8 = v35.read({let sdf_tmp_7: u64 = ::std::clone::Clone::clone(&(v38)); sdf_tmp_7});
let sdf_tmp_9: u8 = 0u8;
sdf_tmp_8 == sdf_tmp_9};
if sdf_tmp_10 {return {let sdf_tmp_16: ::std::result::Result<::std::string::String,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_14: SdfBytes = {let sdf_tmp_11: SdfBytes = ::std::clone::Clone::clone(&((*v35)));
let sdf_tmp_12: u64 = 0u64;
let sdf_tmp_13: u64 = ::std::clone::Clone::clone(&(v38));
sdf_tmp_11.slice(sdf_tmp_12,sdf_tmp_13)};
let sdf_tmp_15: u64 = ::std::clone::Clone::clone(&(v36));
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(sdf_tmp_14,sdf_tmp_15)};
match sdf_tmp_16 {::std::result::Result::Ok(v40) => {{let sdf_tmp_20: ::std::result::Result<SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure> = {let sdf_tmp_19: SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string = SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string {MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_value: ::std::clone::Clone::clone(&(v40)),MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult8_consumed: {let sdf_tmp_17: u64 = ::std::clone::Clone::clone(&(v38));
let sdf_tmp_18: u64 = 1u64;
sdf_tmp_17.checked_add(sdf_tmp_18).expect("SDF trap")},};
::std::result::Result::Ok(sdf_tmp_19)}; sdf_tmp_20}},
::std::result::Result::Err(v41) => {{let sdf_tmp_23: ::std::result::Result<SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure> = {let sdf_tmp_22: SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure = {let sdf_tmp_21: SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure = ::std::clone::Clone::clone(&(v41));
SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text(sdf_tmp_21)};
::std::result::Result::Err(sdf_tmp_22)}; sdf_tmp_23}},
}};(); unreachable!("SDF noncompletion")} else {()}}; sdf_tmp_24};v38 = {let sdf_tmp_25: u64 = ::std::clone::Clone::clone(&(v38));
let sdf_tmp_26: u64 = 1u64;
sdf_tmp_25.checked_add(sdf_tmp_26).expect("SDF trap")};()};};{let sdf_tmp_30: ::std::result::Result<SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure> = {let sdf_tmp_29: SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure = {let sdf_tmp_28: SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset = SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset {MM2_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset13_byte_5foffset: ::std::clone::Clone::clone(&(v38)),};
SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator(sdf_tmp_28)};
::std::result::Result::Err(sdf_tmp_29)}; sdf_tmp_30}}}}

pub fn SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstring(v43: SdfBytes,v44: u64)->::std::result::Result<SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure>{SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstring_sdf_shared(&v43,v44)}


 fn SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstring_sdf_shared(v43: &SdfBytes,v44: u64) -> ::std::result::Result<SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure> {{{let v45: u64 = v43.len();let mut v46: u64 = 0u64;'sdf_loop_47: loop {let sdf_tmp_20: bool = {let sdf_tmp_6: bool = {let sdf_tmp_2: bool = {let sdf_tmp_0: u64 = ::std::clone::Clone::clone(&(v46));
let sdf_tmp_1: u64 = ::std::clone::Clone::clone(&(v45));
sdf_tmp_0 < sdf_tmp_1};
if sdf_tmp_2 {{let sdf_tmp_5: bool = {let sdf_tmp_3: u64 = ::std::clone::Clone::clone(&(v46));
let sdf_tmp_4: u64 = ::std::clone::Clone::clone(&(v44));
sdf_tmp_3 < sdf_tmp_4}; sdf_tmp_5}} else {false}}; sdf_tmp_6}; if !sdf_tmp_20 {break 'sdf_loop_47;}{let _ = {let sdf_tmp_17: () = {let sdf_tmp_10: bool = {let sdf_tmp_8: u8 = v43.read({let sdf_tmp_7: u64 = ::std::clone::Clone::clone(&(v46)); sdf_tmp_7});
let sdf_tmp_9: u8 = 0u8;
sdf_tmp_8 == sdf_tmp_9};
if sdf_tmp_10 {return {let sdf_tmp_16: SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes = SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes {MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_value: {let sdf_tmp_11: SdfBytes = ::std::clone::Clone::clone(&((*v43)));
let sdf_tmp_12: u64 = 0u64;
let sdf_tmp_13: u64 = ::std::clone::Clone::clone(&(v46));
sdf_tmp_11.slice(sdf_tmp_12,sdf_tmp_13)},MM2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult8_consumed: {let sdf_tmp_14: u64 = ::std::clone::Clone::clone(&(v46));
let sdf_tmp_15: u64 = 1u64;
sdf_tmp_14.checked_add(sdf_tmp_15).expect("SDF trap")},};
::std::result::Result::Ok(sdf_tmp_16)};(); unreachable!("SDF noncompletion")} else {()}}; sdf_tmp_17};v46 = {let sdf_tmp_18: u64 = ::std::clone::Clone::clone(&(v46));
let sdf_tmp_19: u64 = 1u64;
sdf_tmp_18.checked_add(sdf_tmp_19).expect("SDF trap")};()};};{let sdf_tmp_23: ::std::result::Result<SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure> = {let sdf_tmp_22: SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure = {let sdf_tmp_21: SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset = SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset {MM2_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset13_byte_5foffset: ::std::clone::Clone::clone(&(v46)),};
SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator(sdf_tmp_21)};
::std::result::Result::Err(sdf_tmp_22)}; sdf_tmp_23}}}}

pub fn SdfFF1_56_E3_17_sdf_2ebyte_5ftext1_127_write_5fnative_5fc_5fstring(v49: SdfBytes,v50: u64)->::std::result::Result<SdfBytes,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure>{SdfFF1_56_E3_17_sdf_2ebyte_5ftext1_127_write_5fnative_5fc_5fstring_sdf_shared(&v49,v50)}


 fn SdfFF1_56_E3_17_sdf_2ebyte_5ftext1_127_write_5fnative_5fc_5fstring_sdf_shared(v49: &SdfBytes,v50: u64) -> ::std::result::Result<SdfBytes,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure> {{{let v51: u64 = v49.len();let mut v52: u64 = 0u64;'sdf_loop_53: loop {let sdf_tmp_12: bool = {let sdf_tmp_2: bool = {let sdf_tmp_0: u64 = ::std::clone::Clone::clone(&(v52));
let sdf_tmp_1: u64 = ::std::clone::Clone::clone(&(v51));
sdf_tmp_0 < sdf_tmp_1}; sdf_tmp_2}; if !sdf_tmp_12 {break 'sdf_loop_53;}{let _ = {let sdf_tmp_9: () = {let sdf_tmp_6: bool = {let sdf_tmp_4: u8 = v49.read({let sdf_tmp_3: u64 = ::std::clone::Clone::clone(&(v52)); sdf_tmp_3});
let sdf_tmp_5: u8 = 0u8;
sdf_tmp_4 == sdf_tmp_5};
if sdf_tmp_6 {return {let sdf_tmp_8: SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure = {let sdf_tmp_7: SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset = SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset {MM2_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset13_byte_5foffset: ::std::clone::Clone::clone(&(v52)),};
SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul(sdf_tmp_7)};
::std::result::Result::Err(sdf_tmp_8)};(); unreachable!("SDF noncompletion")} else {()}}; sdf_tmp_9};v52 = {let sdf_tmp_10: u64 = ::std::clone::Clone::clone(&(v52));
let sdf_tmp_11: u64 = 1u64;
sdf_tmp_10.checked_add(sdf_tmp_11).expect("SDF trap")};()};};let _ = {let sdf_tmp_22: () = {let sdf_tmp_17: bool = {let sdf_tmp_15: u64 = {let sdf_tmp_13: u64 = ::std::clone::Clone::clone(&(v51));
let sdf_tmp_14: u64 = 1u64;
sdf_tmp_13.checked_add(sdf_tmp_14).expect("SDF trap")};
let sdf_tmp_16: u64 = ::std::clone::Clone::clone(&(v50));
sdf_tmp_15 > sdf_tmp_16};
if sdf_tmp_17 {return {let sdf_tmp_21: SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure = {let sdf_tmp_20: SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit = SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit {MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit9_requested: {let sdf_tmp_18: u64 = ::std::clone::Clone::clone(&(v51));
let sdf_tmp_19: u64 = 1u64;
sdf_tmp_18.checked_add(sdf_tmp_19).expect("SDF trap")},MM2_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit7_maximum: ::std::clone::Clone::clone(&(v50)),};
SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit(sdf_tmp_20)};
::std::result::Result::Err(sdf_tmp_21)};(); unreachable!("SDF noncompletion")} else {()}}; sdf_tmp_22};{let sdf_tmp_25: u64 = {let sdf_tmp_23: u64 = ::std::clone::Clone::clone(&(v51));
let sdf_tmp_24: u64 = 1u64;
sdf_tmp_23.checked_add(sdf_tmp_24).expect("SDF trap")};
let mut v54=Some(SdfOwner::allocate(sdf_tmp_25,18446744073709551615u64));{let mut v55: u64 = 0u64;'sdf_loop_56: loop {let sdf_tmp_34: bool = {let sdf_tmp_28: bool = {let sdf_tmp_26: u64 = ::std::clone::Clone::clone(&(v55));
let sdf_tmp_27: u64 = ::std::clone::Clone::clone(&(v51));
sdf_tmp_26 < sdf_tmp_27}; sdf_tmp_28}; if !sdf_tmp_34 {break 'sdf_loop_56;}{let sdf_tmp_29: u64 = ::std::clone::Clone::clone(&(v55));
let sdf_tmp_31: u8 = v49.read({let sdf_tmp_30: u64 = ::std::clone::Clone::clone(&(v55)); sdf_tmp_30});
v54.as_ref().expect("SDF moved owner").write(sdf_tmp_29,sdf_tmp_31);v55 = {let sdf_tmp_32: u64 = ::std::clone::Clone::clone(&(v55));
let sdf_tmp_33: u64 = 1u64;
sdf_tmp_32.checked_add(sdf_tmp_33).expect("SDF trap")};()};};let sdf_tmp_35: u64 = ::std::clone::Clone::clone(&(v51));
let sdf_tmp_36: u8 = 0u8;
v54.as_ref().expect("SDF moved owner").write(sdf_tmp_35,sdf_tmp_36);return {let sdf_tmp_39: ::std::result::Result<SdfBytes,SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit> = {let sdf_tmp_38: u64 = ::std::clone::Clone::clone(&(v50));
let sdf_tmp_37=v54.as_ref().expect("SDF moved owner").view(false);SdfFF1_36_E3_17_sdf_2ebyte_5ftext1_18_snapshot(sdf_tmp_37,sdf_tmp_38)};
match sdf_tmp_39 {::std::result::Result::Ok(v57) => {{let sdf_tmp_41: ::std::result::Result<SdfBytes,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure> = {let sdf_tmp_40: SdfBytes = ::std::clone::Clone::clone(&(v57));
::std::result::Result::Ok(sdf_tmp_40)}; sdf_tmp_41}},
::std::result::Result::Err(v58) => {{let sdf_tmp_44: ::std::result::Result<SdfBytes,SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure> = {let sdf_tmp_43: SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure = {let sdf_tmp_42: SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit = ::std::clone::Clone::clone(&(v58));
SdfTN1_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure::MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit(sdf_tmp_42)};
::std::result::Result::Err(sdf_tmp_43)}; sdf_tmp_44}},
}};(); unreachable!("SDF noncompletion")};};(); unreachable!("SDF noncompletion")}}}

pub fn SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArg(v63: ::std::string::String,v64: ::std::string::String) -> SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg {{{{let sdf_tmp_0: SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg = SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg {MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg4_name: ::std::clone::Clone::clone(&(v63)),MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg5_value: ::std::clone::Clone::clone(&(v64)),}; sdf_tmp_0}}}}

pub fn SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage(v70: ::std::string::String,v71: ::std::option::Option<::std::string::String>,v72: ::std::vec::Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg>)->SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message{SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage_sdf_shared(v70,v71,&v72)}


 fn SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage_sdf_shared(v70: ::std::string::String,v71: ::std::option::Option<::std::string::String>,v72: &::std::vec::Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg>) -> SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message {{{{let sdf_tmp_0: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message = SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message {MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback: ::std::clone::Clone::clone(&(v70)),MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message3_key: ::std::clone::Clone::clone(&(v71)),MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message9_arguments: ::std::clone::Clone::clone(&((*v72))),}; sdf_tmp_0}}}}

pub fn SdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(v77: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v78: ::std::option::Option<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>)->SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label{SdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel_sdf_shared(&v77,v78)}


 fn SdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel_sdf_shared(v77: &provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v78: ::std::option::Option<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>) -> SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label {{{{let sdf_tmp_0: SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label = SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label {MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label8_location: ::std::clone::Clone::clone(&((*v77))),MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label7_message: ::std::clone::Clone::clone(&(v78)),}; sdf_tmp_0}}}}

pub fn SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(v83: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v84: ::std::string::String)->SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit{SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit_sdf_shared(&v83,v84)}


 fn SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit_sdf_shared(v83: &provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v84: ::std::string::String) -> SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit {{{{let sdf_tmp_0: SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit = SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit {MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit8_location: ::std::clone::Clone::clone(&((*v83))),MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit11_replacement: ::std::clone::Clone::clone(&(v84)),}; sdf_tmp_0}}}}

pub fn SdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(v89: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,v90: ::std::vec::Vec<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit>)->SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix{SdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix_sdf_shared(&v89,&v90)}


 fn SdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix_sdf_shared(v89: &SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,v90: &::std::vec::Vec<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit>) -> SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix {{{{let sdf_tmp_0: SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix = SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix {MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix7_message: ::std::clone::Clone::clone(&((*v89))),MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix5_edits: ::std::clone::Clone::clone(&((*v90))),}; sdf_tmp_0}}}}

pub fn SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(v100: ::std::string::String,v101: ::std::option::Option<::std::string::String>,v102: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,v103: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>,v104: ::std::vec::Vec<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label>,v105: ::std::vec::Vec<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,v106: ::std::vec::Vec<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix>)->SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic{SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic_sdf_shared(v100,v101,&v102,v103,&v104,&v105,&v106)}


 fn SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic_sdf_shared(v100: ::std::string::String,v101: ::std::option::Option<::std::string::String>,v102: &SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,v103: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>,v104: &::std::vec::Vec<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label>,v105: &::std::vec::Vec<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,v106: &::std::vec::Vec<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix>) -> SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic {{{{let sdf_tmp_0: SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic = SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic {MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic8_severity: ::std::clone::Clone::clone(&(v100)),MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic4_code: ::std::clone::Clone::clone(&(v101)),MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_message: ::std::clone::Clone::clone(&((*v102))),MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_primary: ::std::clone::Clone::clone(&(v103)),MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic6_labels: ::std::clone::Clone::clone(&((*v104))),MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_notes: ::std::clone::Clone::clone(&((*v105))),MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_fixes: ::std::clone::Clone::clone(&((*v106))),}; sdf_tmp_0}}}}

pub fn SdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(v110: ::std::vec::Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic>)->SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet{SdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet_sdf_shared(&v110)}


 fn SdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet_sdf_shared(v110: &::std::vec::Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic>) -> SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet {{{{let sdf_tmp_0: SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet = SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet {MM2_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet11_diagnostics: ::std::clone::Clone::clone(&((*v110))),}; sdf_tmp_0}}}}

pub fn SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot(v115: ::std::string::String,v116: SdfBytes)->SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot{SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot_sdf_shared(v115,&v116)}


 fn SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot_sdf_shared(v115: ::std::string::String,v116: &SdfBytes) -> SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot {{{{let sdf_tmp_0: SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot = SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot {MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot6_source: ::std::clone::Clone::clone(&(v115)),MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot5_input: ::std::clone::Clone::clone(&((*v116))),}; sdf_tmp_0}}}}

pub(crate) fn SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(v118: u64) -> ::std::result::Result<SdfBytes,::std::string::String> {{{let mut v119: u64 = ::std::clone::Clone::clone(&(v118));let mut v120: SdfBytes = {SdfBytes::new(vec![])};'sdf_loop_121: loop {'sdf_test_121: {{v120 = {let sdf_tmp_6: SdfBytes = {let sdf_tmp_5: u8 = {let sdf_tmp_4: u64 = {let sdf_tmp_0: u64 = 48u64;
let sdf_tmp_3: u64 = {let sdf_tmp_1: u64 = ::std::clone::Clone::clone(&(v119));
let sdf_tmp_2: u64 = 10u64;
sdf_tmp_1.checked_rem(sdf_tmp_2).expect("SDF trap")};
sdf_tmp_0.checked_add(sdf_tmp_3).expect("SDF trap")};
<u8 as ::std::convert::TryFrom<_>>::try_from(sdf_tmp_4).expect("SDF conversion")};
SdfBytes::new(vec![sdf_tmp_5])};
let sdf_tmp_7: SdfBytes = ::std::clone::Clone::clone(&(v120));
sdf_tmp_6.concat(&sdf_tmp_7)};v119 = {let sdf_tmp_8: u64 = ::std::clone::Clone::clone(&(v119));
let sdf_tmp_9: u64 = 10u64;
sdf_tmp_8.checked_div(sdf_tmp_9).expect("SDF trap")};()};}; 'sdf_condition_121: loop {let sdf_tmp_13: bool = {let sdf_tmp_12: bool = {let sdf_tmp_10: u64 = ::std::clone::Clone::clone(&(v119));
let sdf_tmp_11: u64 = 0u64;
sdf_tmp_10 > sdf_tmp_11}; sdf_tmp_12}; if !sdf_tmp_13 {break 'sdf_loop_121;} break 'sdf_condition_121;};};{let sdf_tmp_15: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_14: SdfBytes = ::std::clone::Clone::clone(&(v120));
::std::result::Result::Ok(sdf_tmp_14)}; sdf_tmp_15}}}}

pub(crate) fn SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(v123: ::std::string::String) -> ::std::result::Result<SdfBytes,::std::string::String> {{{let v124: SdfBytes = {let sdf_tmp_2: ::std::result::Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_0: ::std::string::String = ::std::clone::Clone::clone(&(v123));
let sdf_tmp_1: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(sdf_tmp_0,sdf_tmp_1)};
match sdf_tmp_2 {::std::result::Result::Ok(v129) => {{let sdf_tmp_3: SdfBytes = ::std::clone::Clone::clone(&(v129)); sdf_tmp_3}},
::std::result::Result::Err(v130) => {return {let sdf_tmp_4: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_4)};(); unreachable!("SDF noncompletion")},
}};let mut v125: SdfBytes = {let sdf_tmp_5: u8 = 34u8;
SdfBytes::new(vec![sdf_tmp_5])};let mut v126: u64 = 0u64;'sdf_loop_127: loop {let sdf_tmp_86: bool = {let sdf_tmp_8: bool = {let sdf_tmp_6: u64 = ::std::clone::Clone::clone(&(v126));
let sdf_tmp_7: u64 = v124.len();
sdf_tmp_6 < sdf_tmp_7}; sdf_tmp_8}; if !sdf_tmp_86 {break 'sdf_loop_127;}{let v128: u8 = v124.read({let sdf_tmp_9: u64 = ::std::clone::Clone::clone(&(v126)); sdf_tmp_9});v125 = {let sdf_tmp_10: SdfBytes = ::std::clone::Clone::clone(&(v125));
let sdf_tmp_83: SdfBytes = {let sdf_tmp_13: bool = {let sdf_tmp_11: u8 = ::std::clone::Clone::clone(&(v128));
let sdf_tmp_12: u8 = 34u8;
sdf_tmp_11 == sdf_tmp_12};
if sdf_tmp_13 {{let sdf_tmp_16: SdfBytes = {let sdf_tmp_14: u8 = 92u8;
let sdf_tmp_15: u8 = 34u8;
SdfBytes::new(vec![sdf_tmp_14,sdf_tmp_15])}; sdf_tmp_16}} else {{let sdf_tmp_82: SdfBytes = {let sdf_tmp_19: bool = {let sdf_tmp_17: u8 = ::std::clone::Clone::clone(&(v128));
let sdf_tmp_18: u8 = 92u8;
sdf_tmp_17 == sdf_tmp_18};
if sdf_tmp_19 {{let sdf_tmp_22: SdfBytes = {let sdf_tmp_20: u8 = 92u8;
let sdf_tmp_21: u8 = 92u8;
SdfBytes::new(vec![sdf_tmp_20,sdf_tmp_21])}; sdf_tmp_22}} else {{let sdf_tmp_81: SdfBytes = {let sdf_tmp_25: bool = {let sdf_tmp_23: u8 = ::std::clone::Clone::clone(&(v128));
let sdf_tmp_24: u8 = 32u8;
sdf_tmp_23 < sdf_tmp_24};
if sdf_tmp_25 {{let sdf_tmp_78: SdfBytes = {let sdf_tmp_54: SdfBytes = {let sdf_tmp_30: SdfBytes = {let sdf_tmp_26: u8 = 92u8;
let sdf_tmp_27: u8 = 117u8;
let sdf_tmp_28: u8 = 48u8;
let sdf_tmp_29: u8 = 48u8;
SdfBytes::new(vec![sdf_tmp_26,sdf_tmp_27,sdf_tmp_28,sdf_tmp_29])};
let sdf_tmp_53: SdfBytes = {let sdf_tmp_47: SdfBytes = {let sdf_tmp_31: u8 = 48u8;
let sdf_tmp_32: u8 = 49u8;
let sdf_tmp_33: u8 = 50u8;
let sdf_tmp_34: u8 = 51u8;
let sdf_tmp_35: u8 = 52u8;
let sdf_tmp_36: u8 = 53u8;
let sdf_tmp_37: u8 = 54u8;
let sdf_tmp_38: u8 = 55u8;
let sdf_tmp_39: u8 = 56u8;
let sdf_tmp_40: u8 = 57u8;
let sdf_tmp_41: u8 = 97u8;
let sdf_tmp_42: u8 = 98u8;
let sdf_tmp_43: u8 = 99u8;
let sdf_tmp_44: u8 = 100u8;
let sdf_tmp_45: u8 = 101u8;
let sdf_tmp_46: u8 = 102u8;
SdfBytes::new(vec![sdf_tmp_31,sdf_tmp_32,sdf_tmp_33,sdf_tmp_34,sdf_tmp_35,sdf_tmp_36,sdf_tmp_37,sdf_tmp_38,sdf_tmp_39,sdf_tmp_40,sdf_tmp_41,sdf_tmp_42,sdf_tmp_43,sdf_tmp_44,sdf_tmp_45,sdf_tmp_46])};
let sdf_tmp_51: u64 = {let sdf_tmp_49: u64 = {let sdf_tmp_48: u8 = ::std::clone::Clone::clone(&(v128));
<u64 as ::std::convert::TryFrom<_>>::try_from(sdf_tmp_48).expect("SDF conversion")};
let sdf_tmp_50: u64 = 16u64;
sdf_tmp_49.checked_div(sdf_tmp_50).expect("SDF trap")};
let sdf_tmp_52: u64 = 1u64;
sdf_tmp_47.slice(sdf_tmp_51,sdf_tmp_52)};
sdf_tmp_30.concat(&sdf_tmp_53)};
let sdf_tmp_77: SdfBytes = {let sdf_tmp_71: SdfBytes = {let sdf_tmp_55: u8 = 48u8;
let sdf_tmp_56: u8 = 49u8;
let sdf_tmp_57: u8 = 50u8;
let sdf_tmp_58: u8 = 51u8;
let sdf_tmp_59: u8 = 52u8;
let sdf_tmp_60: u8 = 53u8;
let sdf_tmp_61: u8 = 54u8;
let sdf_tmp_62: u8 = 55u8;
let sdf_tmp_63: u8 = 56u8;
let sdf_tmp_64: u8 = 57u8;
let sdf_tmp_65: u8 = 97u8;
let sdf_tmp_66: u8 = 98u8;
let sdf_tmp_67: u8 = 99u8;
let sdf_tmp_68: u8 = 100u8;
let sdf_tmp_69: u8 = 101u8;
let sdf_tmp_70: u8 = 102u8;
SdfBytes::new(vec![sdf_tmp_55,sdf_tmp_56,sdf_tmp_57,sdf_tmp_58,sdf_tmp_59,sdf_tmp_60,sdf_tmp_61,sdf_tmp_62,sdf_tmp_63,sdf_tmp_64,sdf_tmp_65,sdf_tmp_66,sdf_tmp_67,sdf_tmp_68,sdf_tmp_69,sdf_tmp_70])};
let sdf_tmp_75: u64 = {let sdf_tmp_73: u64 = {let sdf_tmp_72: u8 = ::std::clone::Clone::clone(&(v128));
<u64 as ::std::convert::TryFrom<_>>::try_from(sdf_tmp_72).expect("SDF conversion")};
let sdf_tmp_74: u64 = 16u64;
sdf_tmp_73.checked_rem(sdf_tmp_74).expect("SDF trap")};
let sdf_tmp_76: u64 = 1u64;
sdf_tmp_71.slice(sdf_tmp_75,sdf_tmp_76)};
sdf_tmp_54.concat(&sdf_tmp_77)}; sdf_tmp_78}} else {{let sdf_tmp_80: SdfBytes = {let sdf_tmp_79: u8 = ::std::clone::Clone::clone(&(v128));
SdfBytes::new(vec![sdf_tmp_79])}; sdf_tmp_80}}}; sdf_tmp_81}}}; sdf_tmp_82}}};
sdf_tmp_10.concat(&sdf_tmp_83)};v126 = {let sdf_tmp_84: u64 = ::std::clone::Clone::clone(&(v126));
let sdf_tmp_85: u64 = 1u64;
sdf_tmp_84.checked_add(sdf_tmp_85).expect("SDF trap")};()};};{let sdf_tmp_91: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_90: SdfBytes = {let sdf_tmp_87: SdfBytes = ::std::clone::Clone::clone(&(v125));
let sdf_tmp_89: SdfBytes = {let sdf_tmp_88: u8 = 34u8;
SdfBytes::new(vec![sdf_tmp_88])};
sdf_tmp_87.concat(&sdf_tmp_89)};
::std::result::Result::Ok(sdf_tmp_90)}; sdf_tmp_91}}}}

pub(crate) fn SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_75(v135: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v136: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>)->SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72{SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_75_sdf_shared(&v135,v136)}


 fn SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_75_sdf_shared(v135: &provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v136: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>) -> SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 {{{{let sdf_tmp_0: SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 = SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 {MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73: ::std::clone::Clone::clone(&((*v135))),MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_74: ::std::clone::Clone::clone(&(v136)),}; sdf_tmp_0}}}}

pub(crate) fn SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(v138: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v139: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72,::std::string::String>{SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78_sdf_shared(&v138,&v139)}


 fn SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78_sdf_shared(v138: &provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v139: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72,::std::string::String> {{{let _ = {let sdf_tmp_4: () = {let sdf_tmp_2: bool = {let sdf_tmp_0: ::std::option::Option<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange> = ::std::clone::Clone::clone(&(v138.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location4_text));
let sdf_tmp_1: ::std::option::Option<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange> = {::std::option::Option::None};
sdf_tmp_0 == sdf_tmp_1};
if sdf_tmp_2 {return {let sdf_tmp_3: SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 = SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 {MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73: ::std::clone::Clone::clone(&((*v138))),MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_74: {::std::option::Option::None},};
::std::result::Result::Ok(sdf_tmp_3)};(); unreachable!("SDF noncompletion")} else {()}}; sdf_tmp_4};{let sdf_tmp_5: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot> = ::std::clone::Clone::clone(&((*v139)));
let mut sdf_tmp_72 = sdf_tmp_5.into_iter(); 'sdf_loop_141: loop {let v140 = match sdf_tmp_72.next() {Some(sdf_tmp_73)=>sdf_tmp_73,None=>break 'sdf_loop_141};{let _ = {let sdf_tmp_71: () = {let sdf_tmp_8: bool = {let sdf_tmp_6: ::std::string::String = ::std::clone::Clone::clone(&(v140.MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot6_source));
let sdf_tmp_7: ::std::string::String = ::std::clone::Clone::clone(&(v138.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location6_source));
sdf_tmp_6 == sdf_tmp_7};
if sdf_tmp_8 {let v142: SdfBytes = ::std::clone::Clone::clone(&(v140.MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot5_input));let v143: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = {let sdf_tmp_13: ::std::result::Result<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,::std::string::String> = {let sdf_tmp_9: ::std::string::String = ::std::clone::Clone::clone(&(v138.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location6_source));
let sdf_tmp_10: SdfBytes = ::std::clone::Clone::clone(&(v142));
let sdf_tmp_11: u64 = ::std::clone::Clone::clone(&(v138.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_start));
let sdf_tmp_12: u64 = ::std::clone::Clone::clone(&(v138.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location3_end));
provenance::SdfFF1_51_E3_16_sdf_2eprovenance9_0_2e2_2e015_text_5flocation(sdf_tmp_9,sdf_tmp_10,sdf_tmp_11,sdf_tmp_12)};
match sdf_tmp_13 {::std::result::Result::Ok(v150) => {{let sdf_tmp_14: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = ::std::clone::Clone::clone(&(v150)); sdf_tmp_14}},
::std::result::Result::Err(v151) => {return {let sdf_tmp_15: ::std::string::String = ::std::clone::Clone::clone(&(v151));
::std::result::Result::Err(sdf_tmp_15)};(); unreachable!("SDF noncompletion")},
}};let _ = {let sdf_tmp_20: () = {let sdf_tmp_18: bool = {let sdf_tmp_16: SdfBytes = ::std::clone::Clone::clone(&(v143.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_bytes));
let sdf_tmp_17: SdfBytes = ::std::clone::Clone::clone(&(v138.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_bytes));
sdf_tmp_16 != sdf_tmp_17};
if sdf_tmp_18 {return {let sdf_tmp_19: ::std::string::String = ::std::string::String::from("source-snapshot-mismatch");
::std::result::Result::Err(sdf_tmp_19)};(); unreachable!("SDF noncompletion")} else {()}}; sdf_tmp_20};let mut v145: u64 = 0u64;let mut v146: u64 = ::std::clone::Clone::clone(&(v138.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_start));{let mut v149: u64 = {let sdf_tmp_21: u64 = 0u64; sdf_tmp_21}; 'sdf_loop_147: loop {'sdf_step_147: {let sdf_tmp_32: bool = {let sdf_tmp_24: bool = {let sdf_tmp_22: u64 = ::std::clone::Clone::clone(&(v149));
let sdf_tmp_23: u64 = ::std::clone::Clone::clone(&(v138.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_start));
sdf_tmp_22 < sdf_tmp_23}; sdf_tmp_24}; if !sdf_tmp_32 {break 'sdf_loop_147;}{let _ = {let sdf_tmp_31: () = {let sdf_tmp_28: bool = {let sdf_tmp_26: u8 = v142.read({let sdf_tmp_25: u64 = ::std::clone::Clone::clone(&(v149)); sdf_tmp_25});
let sdf_tmp_27: u8 = 10u8;
sdf_tmp_26 == sdf_tmp_27};
if sdf_tmp_28 {v145 = {let sdf_tmp_29: u64 = ::std::clone::Clone::clone(&(v149));
let sdf_tmp_30: u64 = 1u64;
sdf_tmp_29.checked_add(sdf_tmp_30).expect("SDF trap")};()} else {()}}; sdf_tmp_31};()};}; v149 = v149.checked_add(1u64).expect("SDF counter step");};};'sdf_loop_148: loop {let sdf_tmp_43: bool = {let sdf_tmp_40: bool = {let sdf_tmp_35: bool = {let sdf_tmp_33: u64 = ::std::clone::Clone::clone(&(v146));
let sdf_tmp_34: u64 = v142.len();
sdf_tmp_33 < sdf_tmp_34};
if sdf_tmp_35 {{let sdf_tmp_39: bool = {let sdf_tmp_37: u8 = v142.read({let sdf_tmp_36: u64 = ::std::clone::Clone::clone(&(v146)); sdf_tmp_36});
let sdf_tmp_38: u8 = 10u8;
sdf_tmp_37 != sdf_tmp_38}; sdf_tmp_39}} else {false}}; sdf_tmp_40}; if !sdf_tmp_43 {break 'sdf_loop_148;}{v146 = {let sdf_tmp_41: u64 = ::std::clone::Clone::clone(&(v146));
let sdf_tmp_42: u64 = 1u64;
sdf_tmp_41.checked_add(sdf_tmp_42).expect("SDF trap")};()};};let _ = {let sdf_tmp_61: () = {let sdf_tmp_58: bool = {let sdf_tmp_46: bool = {let sdf_tmp_44: u64 = ::std::clone::Clone::clone(&(v146));
let sdf_tmp_45: u64 = v142.len();
sdf_tmp_44 < sdf_tmp_45};
if sdf_tmp_46 {{let sdf_tmp_57: bool = {let sdf_tmp_49: bool = {let sdf_tmp_47: u64 = ::std::clone::Clone::clone(&(v146));
let sdf_tmp_48: u64 = ::std::clone::Clone::clone(&(v145));
sdf_tmp_47 > sdf_tmp_48};
if sdf_tmp_49 {{let sdf_tmp_56: bool = {let sdf_tmp_54: u8 = {let sdf_tmp_50: SdfBytes = ::std::clone::Clone::clone(&(v142));
let sdf_tmp_53: u64 = {let sdf_tmp_51: u64 = ::std::clone::Clone::clone(&(v146));
let sdf_tmp_52: u64 = 1u64;
sdf_tmp_51.checked_sub(sdf_tmp_52).expect("SDF trap")};
sdf_tmp_50.read(sdf_tmp_53)};
let sdf_tmp_55: u8 = 13u8;
sdf_tmp_54 == sdf_tmp_55}; sdf_tmp_56}} else {false}}; sdf_tmp_57}} else {false}};
if sdf_tmp_58 {v146 = {let sdf_tmp_59: u64 = ::std::clone::Clone::clone(&(v146));
let sdf_tmp_60: u64 = 1u64;
sdf_tmp_59.checked_sub(sdf_tmp_60).expect("SDF trap")};()} else {()}}; sdf_tmp_61};let v144: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = {let sdf_tmp_66: ::std::result::Result<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,::std::string::String> = {let sdf_tmp_62: ::std::string::String = ::std::clone::Clone::clone(&(v138.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location6_source));
let sdf_tmp_63: SdfBytes = ::std::clone::Clone::clone(&(v142));
let sdf_tmp_64: u64 = ::std::clone::Clone::clone(&(v145));
let sdf_tmp_65: u64 = ::std::clone::Clone::clone(&(v146));
provenance::SdfFF1_51_E3_16_sdf_2eprovenance9_0_2e2_2e015_text_5flocation(sdf_tmp_62,sdf_tmp_63,sdf_tmp_64,sdf_tmp_65)};
match sdf_tmp_66 {::std::result::Result::Ok(v152) => {{let sdf_tmp_67: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = ::std::clone::Clone::clone(&(v152)); sdf_tmp_67}},
::std::result::Result::Err(v153) => {return {let sdf_tmp_68: ::std::string::String = ::std::clone::Clone::clone(&(v153));
::std::result::Result::Err(sdf_tmp_68)};(); unreachable!("SDF noncompletion")},
}};return {let sdf_tmp_70: SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 = SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 {MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73: ::std::clone::Clone::clone(&(v143)),MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_74: {let sdf_tmp_69: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = ::std::clone::Clone::clone(&(v144));
::std::option::Option::Some(sdf_tmp_69)},};
::std::result::Result::Ok(sdf_tmp_70)};(); unreachable!("SDF noncompletion")} else {()}}; sdf_tmp_71};()};};};{let sdf_tmp_75: ::std::result::Result<SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72,::std::string::String> = {let sdf_tmp_74: SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 = SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 {MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73: ::std::clone::Clone::clone(&((*v138))),MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_74: {::std::option::Option::None},};
::std::result::Result::Ok(sdf_tmp_74)}; sdf_tmp_75}}}}

pub(crate) fn SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(v155: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95_sdf_shared(&v155)}


 fn SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95_sdf_shared(v155: &provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_60: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_59: SdfBytes = {let sdf_tmp_56: SdfBytes = {let sdf_tmp_50: SdfBytes = {let sdf_tmp_39: SdfBytes = {let sdf_tmp_36: SdfBytes = {let sdf_tmp_30: SdfBytes = {let sdf_tmp_21: SdfBytes = {let sdf_tmp_18: SdfBytes = {let sdf_tmp_12: SdfBytes = {let sdf_tmp_1: SdfBytes = {let sdf_tmp_0: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_0])};
let sdf_tmp_11: SdfBytes = {let sdf_tmp_2: u8 = 34u8;
let sdf_tmp_3: u8 = 111u8;
let sdf_tmp_4: u8 = 102u8;
let sdf_tmp_5: u8 = 102u8;
let sdf_tmp_6: u8 = 115u8;
let sdf_tmp_7: u8 = 101u8;
let sdf_tmp_8: u8 = 116u8;
let sdf_tmp_9: u8 = 34u8;
let sdf_tmp_10: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_2,sdf_tmp_3,sdf_tmp_4,sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8,sdf_tmp_9,sdf_tmp_10])};
sdf_tmp_1.concat(&sdf_tmp_11)};
let sdf_tmp_17: SdfBytes = {let sdf_tmp_14: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_13: u64 = ::std::clone::Clone::clone(&(v155.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_offset));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(sdf_tmp_13)};
match sdf_tmp_14 {::std::result::Result::Ok(v156) => {{let sdf_tmp_15: SdfBytes = ::std::clone::Clone::clone(&(v156)); sdf_tmp_15}},
::std::result::Result::Err(v157) => {return {let sdf_tmp_16: ::std::string::String = ::std::clone::Clone::clone(&(v157));
::std::result::Result::Err(sdf_tmp_16)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_12.concat(&sdf_tmp_17)};
let sdf_tmp_20: SdfBytes = {let sdf_tmp_19: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_19])};
sdf_tmp_18.concat(&sdf_tmp_20)};
let sdf_tmp_29: SdfBytes = {let sdf_tmp_22: u8 = 34u8;
let sdf_tmp_23: u8 = 108u8;
let sdf_tmp_24: u8 = 105u8;
let sdf_tmp_25: u8 = 110u8;
let sdf_tmp_26: u8 = 101u8;
let sdf_tmp_27: u8 = 34u8;
let sdf_tmp_28: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_22,sdf_tmp_23,sdf_tmp_24,sdf_tmp_25,sdf_tmp_26,sdf_tmp_27,sdf_tmp_28])};
sdf_tmp_21.concat(&sdf_tmp_29)};
let sdf_tmp_35: SdfBytes = {let sdf_tmp_32: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_31: u64 = ::std::clone::Clone::clone(&(v155.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position4_line));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(sdf_tmp_31)};
match sdf_tmp_32 {::std::result::Result::Ok(v158) => {{let sdf_tmp_33: SdfBytes = ::std::clone::Clone::clone(&(v158)); sdf_tmp_33}},
::std::result::Result::Err(v159) => {return {let sdf_tmp_34: ::std::string::String = ::std::clone::Clone::clone(&(v159));
::std::result::Result::Err(sdf_tmp_34)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_30.concat(&sdf_tmp_35)};
let sdf_tmp_38: SdfBytes = {let sdf_tmp_37: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_37])};
sdf_tmp_36.concat(&sdf_tmp_38)};
let sdf_tmp_49: SdfBytes = {let sdf_tmp_40: u8 = 34u8;
let sdf_tmp_41: u8 = 99u8;
let sdf_tmp_42: u8 = 111u8;
let sdf_tmp_43: u8 = 108u8;
let sdf_tmp_44: u8 = 117u8;
let sdf_tmp_45: u8 = 109u8;
let sdf_tmp_46: u8 = 110u8;
let sdf_tmp_47: u8 = 34u8;
let sdf_tmp_48: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_40,sdf_tmp_41,sdf_tmp_42,sdf_tmp_43,sdf_tmp_44,sdf_tmp_45,sdf_tmp_46,sdf_tmp_47,sdf_tmp_48])};
sdf_tmp_39.concat(&sdf_tmp_49)};
let sdf_tmp_55: SdfBytes = {let sdf_tmp_52: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_51: u64 = ::std::clone::Clone::clone(&(v155.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_column));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(sdf_tmp_51)};
match sdf_tmp_52 {::std::result::Result::Ok(v160) => {{let sdf_tmp_53: SdfBytes = ::std::clone::Clone::clone(&(v160)); sdf_tmp_53}},
::std::result::Result::Err(v161) => {return {let sdf_tmp_54: ::std::string::String = ::std::clone::Clone::clone(&(v161));
::std::result::Result::Err(sdf_tmp_54)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_50.concat(&sdf_tmp_55)};
let sdf_tmp_58: SdfBytes = {let sdf_tmp_57: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_57])};
sdf_tmp_56.concat(&sdf_tmp_58)};
::std::result::Result::Ok(sdf_tmp_59)}; sdf_tmp_60}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(v163: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v164: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103_sdf_shared(&v163,&v164)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103_sdf_shared(v163: &provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v164: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{let v165: SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 = {let sdf_tmp_0: ::std::result::Result<SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72,::std::string::String> = {SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78_sdf_shared(v163,v164)};
match sdf_tmp_0 {::std::result::Result::Ok(v166) => {{let sdf_tmp_1: SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 = ::std::clone::Clone::clone(&(v166)); sdf_tmp_1}},
::std::result::Result::Err(v167) => {return {let sdf_tmp_2: ::std::string::String = ::std::clone::Clone::clone(&(v167));
::std::result::Result::Err(sdf_tmp_2)};(); unreachable!("SDF noncompletion")},
}};{let sdf_tmp_156: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_155: SdfBytes = {let sdf_tmp_152: SdfBytes = {let sdf_tmp_134: SdfBytes = {let sdf_tmp_118: SdfBytes = {let sdf_tmp_115: SdfBytes = {let sdf_tmp_69: SdfBytes = {let sdf_tmp_60: SdfBytes = {let sdf_tmp_57: SdfBytes = {let sdf_tmp_51: SdfBytes = {let sdf_tmp_43: SdfBytes = {let sdf_tmp_40: SdfBytes = {let sdf_tmp_34: SdfBytes = {let sdf_tmp_24: SdfBytes = {let sdf_tmp_21: SdfBytes = {let sdf_tmp_15: SdfBytes = {let sdf_tmp_4: SdfBytes = {let sdf_tmp_3: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_3])};
let sdf_tmp_14: SdfBytes = {let sdf_tmp_5: u8 = 34u8;
let sdf_tmp_6: u8 = 115u8;
let sdf_tmp_7: u8 = 111u8;
let sdf_tmp_8: u8 = 117u8;
let sdf_tmp_9: u8 = 114u8;
let sdf_tmp_10: u8 = 99u8;
let sdf_tmp_11: u8 = 101u8;
let sdf_tmp_12: u8 = 34u8;
let sdf_tmp_13: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8,sdf_tmp_9,sdf_tmp_10,sdf_tmp_11,sdf_tmp_12,sdf_tmp_13])};
sdf_tmp_4.concat(&sdf_tmp_14)};
let sdf_tmp_20: SdfBytes = {let sdf_tmp_17: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_16: ::std::string::String = ::std::clone::Clone::clone(&(v165.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location6_source));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_16)};
match sdf_tmp_17 {::std::result::Result::Ok(v168) => {{let sdf_tmp_18: SdfBytes = ::std::clone::Clone::clone(&(v168)); sdf_tmp_18}},
::std::result::Result::Err(v169) => {return {let sdf_tmp_19: ::std::string::String = ::std::clone::Clone::clone(&(v169));
::std::result::Result::Err(sdf_tmp_19)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_15.concat(&sdf_tmp_20)};
let sdf_tmp_23: SdfBytes = {let sdf_tmp_22: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_22])};
sdf_tmp_21.concat(&sdf_tmp_23)};
let sdf_tmp_33: SdfBytes = {let sdf_tmp_25: u8 = 34u8;
let sdf_tmp_26: u8 = 115u8;
let sdf_tmp_27: u8 = 116u8;
let sdf_tmp_28: u8 = 97u8;
let sdf_tmp_29: u8 = 114u8;
let sdf_tmp_30: u8 = 116u8;
let sdf_tmp_31: u8 = 34u8;
let sdf_tmp_32: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_25,sdf_tmp_26,sdf_tmp_27,sdf_tmp_28,sdf_tmp_29,sdf_tmp_30,sdf_tmp_31,sdf_tmp_32])};
sdf_tmp_24.concat(&sdf_tmp_33)};
let sdf_tmp_39: SdfBytes = {let sdf_tmp_36: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_35: u64 = ::std::clone::Clone::clone(&(v165.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_start));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(sdf_tmp_35)};
match sdf_tmp_36 {::std::result::Result::Ok(v170) => {{let sdf_tmp_37: SdfBytes = ::std::clone::Clone::clone(&(v170)); sdf_tmp_37}},
::std::result::Result::Err(v171) => {return {let sdf_tmp_38: ::std::string::String = ::std::clone::Clone::clone(&(v171));
::std::result::Result::Err(sdf_tmp_38)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_34.concat(&sdf_tmp_39)};
let sdf_tmp_42: SdfBytes = {let sdf_tmp_41: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_41])};
sdf_tmp_40.concat(&sdf_tmp_42)};
let sdf_tmp_50: SdfBytes = {let sdf_tmp_44: u8 = 34u8;
let sdf_tmp_45: u8 = 101u8;
let sdf_tmp_46: u8 = 110u8;
let sdf_tmp_47: u8 = 100u8;
let sdf_tmp_48: u8 = 34u8;
let sdf_tmp_49: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_44,sdf_tmp_45,sdf_tmp_46,sdf_tmp_47,sdf_tmp_48,sdf_tmp_49])};
sdf_tmp_43.concat(&sdf_tmp_50)};
let sdf_tmp_56: SdfBytes = {let sdf_tmp_53: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_52: u64 = ::std::clone::Clone::clone(&(v165.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location3_end));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(sdf_tmp_52)};
match sdf_tmp_53 {::std::result::Result::Ok(v172) => {{let sdf_tmp_54: SdfBytes = ::std::clone::Clone::clone(&(v172)); sdf_tmp_54}},
::std::result::Result::Err(v173) => {return {let sdf_tmp_55: ::std::string::String = ::std::clone::Clone::clone(&(v173));
::std::result::Result::Err(sdf_tmp_55)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_51.concat(&sdf_tmp_56)};
let sdf_tmp_59: SdfBytes = {let sdf_tmp_58: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_58])};
sdf_tmp_57.concat(&sdf_tmp_59)};
let sdf_tmp_68: SdfBytes = {let sdf_tmp_61: u8 = 34u8;
let sdf_tmp_62: u8 = 116u8;
let sdf_tmp_63: u8 = 101u8;
let sdf_tmp_64: u8 = 120u8;
let sdf_tmp_65: u8 = 116u8;
let sdf_tmp_66: u8 = 34u8;
let sdf_tmp_67: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_61,sdf_tmp_62,sdf_tmp_63,sdf_tmp_64,sdf_tmp_65,sdf_tmp_66,sdf_tmp_67])};
sdf_tmp_60.concat(&sdf_tmp_68)};
let sdf_tmp_114: SdfBytes = {let sdf_tmp_70: ::std::option::Option<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange> = ::std::clone::Clone::clone(&(v165.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location4_text));
match sdf_tmp_70 {::std::option::Option::Some(v174) => {{let sdf_tmp_108: SdfBytes = {let sdf_tmp_105: SdfBytes = {let sdf_tmp_99: SdfBytes = {let sdf_tmp_91: SdfBytes = {let sdf_tmp_88: SdfBytes = {let sdf_tmp_82: SdfBytes = {let sdf_tmp_72: SdfBytes = {let sdf_tmp_71: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_71])};
let sdf_tmp_81: SdfBytes = {let sdf_tmp_73: u8 = 34u8;
let sdf_tmp_74: u8 = 115u8;
let sdf_tmp_75: u8 = 116u8;
let sdf_tmp_76: u8 = 97u8;
let sdf_tmp_77: u8 = 114u8;
let sdf_tmp_78: u8 = 116u8;
let sdf_tmp_79: u8 = 34u8;
let sdf_tmp_80: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_73,sdf_tmp_74,sdf_tmp_75,sdf_tmp_76,sdf_tmp_77,sdf_tmp_78,sdf_tmp_79,sdf_tmp_80])};
sdf_tmp_72.concat(&sdf_tmp_81)};
let sdf_tmp_87: SdfBytes = {let sdf_tmp_84: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_83: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position = ::std::clone::Clone::clone(&(v174.MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange5_start));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95_sdf_shared(&sdf_tmp_83)};
match sdf_tmp_84 {::std::result::Result::Ok(v175) => {{let sdf_tmp_85: SdfBytes = ::std::clone::Clone::clone(&(v175)); sdf_tmp_85}},
::std::result::Result::Err(v176) => {return {let sdf_tmp_86: ::std::string::String = ::std::clone::Clone::clone(&(v176));
::std::result::Result::Err(sdf_tmp_86)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_82.concat(&sdf_tmp_87)};
let sdf_tmp_90: SdfBytes = {let sdf_tmp_89: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_89])};
sdf_tmp_88.concat(&sdf_tmp_90)};
let sdf_tmp_98: SdfBytes = {let sdf_tmp_92: u8 = 34u8;
let sdf_tmp_93: u8 = 101u8;
let sdf_tmp_94: u8 = 110u8;
let sdf_tmp_95: u8 = 100u8;
let sdf_tmp_96: u8 = 34u8;
let sdf_tmp_97: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_92,sdf_tmp_93,sdf_tmp_94,sdf_tmp_95,sdf_tmp_96,sdf_tmp_97])};
sdf_tmp_91.concat(&sdf_tmp_98)};
let sdf_tmp_104: SdfBytes = {let sdf_tmp_101: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_100: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position = ::std::clone::Clone::clone(&(v174.MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange3_end));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95_sdf_shared(&sdf_tmp_100)};
match sdf_tmp_101 {::std::result::Result::Ok(v177) => {{let sdf_tmp_102: SdfBytes = ::std::clone::Clone::clone(&(v177)); sdf_tmp_102}},
::std::result::Result::Err(v178) => {return {let sdf_tmp_103: ::std::string::String = ::std::clone::Clone::clone(&(v178));
::std::result::Result::Err(sdf_tmp_103)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_99.concat(&sdf_tmp_104)};
let sdf_tmp_107: SdfBytes = {let sdf_tmp_106: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_106])};
sdf_tmp_105.concat(&sdf_tmp_107)}; sdf_tmp_108}},
::std::option::Option::None => {{let sdf_tmp_113: SdfBytes = {let sdf_tmp_109: u8 = 110u8;
let sdf_tmp_110: u8 = 117u8;
let sdf_tmp_111: u8 = 108u8;
let sdf_tmp_112: u8 = 108u8;
SdfBytes::new(vec![sdf_tmp_109,sdf_tmp_110,sdf_tmp_111,sdf_tmp_112])}; sdf_tmp_113}},
}};
sdf_tmp_69.concat(&sdf_tmp_114)};
let sdf_tmp_117: SdfBytes = {let sdf_tmp_116: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_116])};
sdf_tmp_115.concat(&sdf_tmp_117)};
let sdf_tmp_133: SdfBytes = {let sdf_tmp_119: u8 = 34u8;
let sdf_tmp_120: u8 = 115u8;
let sdf_tmp_121: u8 = 111u8;
let sdf_tmp_122: u8 = 117u8;
let sdf_tmp_123: u8 = 114u8;
let sdf_tmp_124: u8 = 99u8;
let sdf_tmp_125: u8 = 101u8;
let sdf_tmp_126: u8 = 95u8;
let sdf_tmp_127: u8 = 108u8;
let sdf_tmp_128: u8 = 105u8;
let sdf_tmp_129: u8 = 110u8;
let sdf_tmp_130: u8 = 101u8;
let sdf_tmp_131: u8 = 34u8;
let sdf_tmp_132: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_119,sdf_tmp_120,sdf_tmp_121,sdf_tmp_122,sdf_tmp_123,sdf_tmp_124,sdf_tmp_125,sdf_tmp_126,sdf_tmp_127,sdf_tmp_128,sdf_tmp_129,sdf_tmp_130,sdf_tmp_131,sdf_tmp_132])};
sdf_tmp_118.concat(&sdf_tmp_133)};
let sdf_tmp_151: SdfBytes = {let sdf_tmp_135: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location> = ::std::clone::Clone::clone(&(v165.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_74));
match sdf_tmp_135 {::std::option::Option::Some(v179) => {{let sdf_tmp_145: SdfBytes = {let sdf_tmp_142: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_141: ::std::string::String = {let sdf_tmp_138: ::std::result::Result<::std::string::String,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_136: SdfBytes = ::std::clone::Clone::clone(&(v179.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_bytes));
let sdf_tmp_137: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(sdf_tmp_136,sdf_tmp_137)};
match sdf_tmp_138 {::std::result::Result::Ok(v180) => {{let sdf_tmp_139: ::std::string::String = ::std::clone::Clone::clone(&(v180)); sdf_tmp_139}},
::std::result::Result::Err(v181) => {return {let sdf_tmp_140: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_140)};(); unreachable!("SDF noncompletion")},
}};
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_141)};
match sdf_tmp_142 {::std::result::Result::Ok(v182) => {{let sdf_tmp_143: SdfBytes = ::std::clone::Clone::clone(&(v182)); sdf_tmp_143}},
::std::result::Result::Err(v183) => {return {let sdf_tmp_144: ::std::string::String = ::std::clone::Clone::clone(&(v183));
::std::result::Result::Err(sdf_tmp_144)};(); unreachable!("SDF noncompletion")},
}}; sdf_tmp_145}},
::std::option::Option::None => {{let sdf_tmp_150: SdfBytes = {let sdf_tmp_146: u8 = 110u8;
let sdf_tmp_147: u8 = 117u8;
let sdf_tmp_148: u8 = 108u8;
let sdf_tmp_149: u8 = 108u8;
SdfBytes::new(vec![sdf_tmp_146,sdf_tmp_147,sdf_tmp_148,sdf_tmp_149])}; sdf_tmp_150}},
}};
sdf_tmp_134.concat(&sdf_tmp_151)};
let sdf_tmp_154: SdfBytes = {let sdf_tmp_153: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_153])};
sdf_tmp_152.concat(&sdf_tmp_154)};
::std::result::Result::Ok(sdf_tmp_155)}; sdf_tmp_156}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125(v185: SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg,v186: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125_sdf_shared(&v185,&v186)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125_sdf_shared(v185: &SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg,v186: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_39: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_38: SdfBytes = {let sdf_tmp_35: SdfBytes = {let sdf_tmp_29: SdfBytes = {let sdf_tmp_19: SdfBytes = {let sdf_tmp_16: SdfBytes = {let sdf_tmp_10: SdfBytes = {let sdf_tmp_1: SdfBytes = {let sdf_tmp_0: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_0])};
let sdf_tmp_9: SdfBytes = {let sdf_tmp_2: u8 = 34u8;
let sdf_tmp_3: u8 = 110u8;
let sdf_tmp_4: u8 = 97u8;
let sdf_tmp_5: u8 = 109u8;
let sdf_tmp_6: u8 = 101u8;
let sdf_tmp_7: u8 = 34u8;
let sdf_tmp_8: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_2,sdf_tmp_3,sdf_tmp_4,sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8])};
sdf_tmp_1.concat(&sdf_tmp_9)};
let sdf_tmp_15: SdfBytes = {let sdf_tmp_12: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_11: ::std::string::String = ::std::clone::Clone::clone(&(v185.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg4_name));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_11)};
match sdf_tmp_12 {::std::result::Result::Ok(v187) => {{let sdf_tmp_13: SdfBytes = ::std::clone::Clone::clone(&(v187)); sdf_tmp_13}},
::std::result::Result::Err(v188) => {return {let sdf_tmp_14: ::std::string::String = ::std::clone::Clone::clone(&(v188));
::std::result::Result::Err(sdf_tmp_14)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_10.concat(&sdf_tmp_15)};
let sdf_tmp_18: SdfBytes = {let sdf_tmp_17: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_17])};
sdf_tmp_16.concat(&sdf_tmp_18)};
let sdf_tmp_28: SdfBytes = {let sdf_tmp_20: u8 = 34u8;
let sdf_tmp_21: u8 = 118u8;
let sdf_tmp_22: u8 = 97u8;
let sdf_tmp_23: u8 = 108u8;
let sdf_tmp_24: u8 = 117u8;
let sdf_tmp_25: u8 = 101u8;
let sdf_tmp_26: u8 = 34u8;
let sdf_tmp_27: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_20,sdf_tmp_21,sdf_tmp_22,sdf_tmp_23,sdf_tmp_24,sdf_tmp_25,sdf_tmp_26,sdf_tmp_27])};
sdf_tmp_19.concat(&sdf_tmp_28)};
let sdf_tmp_34: SdfBytes = {let sdf_tmp_31: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_30: ::std::string::String = ::std::clone::Clone::clone(&(v185.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg5_value));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_30)};
match sdf_tmp_31 {::std::result::Result::Ok(v189) => {{let sdf_tmp_32: SdfBytes = ::std::clone::Clone::clone(&(v189)); sdf_tmp_32}},
::std::result::Result::Err(v190) => {return {let sdf_tmp_33: ::std::string::String = ::std::clone::Clone::clone(&(v190));
::std::result::Result::Err(sdf_tmp_33)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_29.concat(&sdf_tmp_34)};
let sdf_tmp_37: SdfBytes = {let sdf_tmp_36: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_36])};
sdf_tmp_35.concat(&sdf_tmp_37)};
::std::result::Result::Ok(sdf_tmp_38)}; sdf_tmp_39}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(v192: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,v193: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132_sdf_shared(&v192,&v193)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132_sdf_shared(v192: &SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,v193: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_87: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_86: SdfBytes = {let sdf_tmp_83: SdfBytes = {let sdf_tmp_61: SdfBytes = {let sdf_tmp_47: SdfBytes = {let sdf_tmp_44: SdfBytes = {let sdf_tmp_31: SdfBytes = {let sdf_tmp_23: SdfBytes = {let sdf_tmp_20: SdfBytes = {let sdf_tmp_14: SdfBytes = {let sdf_tmp_1: SdfBytes = {let sdf_tmp_0: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_0])};
let sdf_tmp_13: SdfBytes = {let sdf_tmp_2: u8 = 34u8;
let sdf_tmp_3: u8 = 102u8;
let sdf_tmp_4: u8 = 97u8;
let sdf_tmp_5: u8 = 108u8;
let sdf_tmp_6: u8 = 108u8;
let sdf_tmp_7: u8 = 98u8;
let sdf_tmp_8: u8 = 97u8;
let sdf_tmp_9: u8 = 99u8;
let sdf_tmp_10: u8 = 107u8;
let sdf_tmp_11: u8 = 34u8;
let sdf_tmp_12: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_2,sdf_tmp_3,sdf_tmp_4,sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8,sdf_tmp_9,sdf_tmp_10,sdf_tmp_11,sdf_tmp_12])};
sdf_tmp_1.concat(&sdf_tmp_13)};
let sdf_tmp_19: SdfBytes = {let sdf_tmp_16: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_15: ::std::string::String = ::std::clone::Clone::clone(&(v192.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_15)};
match sdf_tmp_16 {::std::result::Result::Ok(v194) => {{let sdf_tmp_17: SdfBytes = ::std::clone::Clone::clone(&(v194)); sdf_tmp_17}},
::std::result::Result::Err(v195) => {return {let sdf_tmp_18: ::std::string::String = ::std::clone::Clone::clone(&(v195));
::std::result::Result::Err(sdf_tmp_18)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_14.concat(&sdf_tmp_19)};
let sdf_tmp_22: SdfBytes = {let sdf_tmp_21: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_21])};
sdf_tmp_20.concat(&sdf_tmp_22)};
let sdf_tmp_30: SdfBytes = {let sdf_tmp_24: u8 = 34u8;
let sdf_tmp_25: u8 = 107u8;
let sdf_tmp_26: u8 = 101u8;
let sdf_tmp_27: u8 = 121u8;
let sdf_tmp_28: u8 = 34u8;
let sdf_tmp_29: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_24,sdf_tmp_25,sdf_tmp_26,sdf_tmp_27,sdf_tmp_28,sdf_tmp_29])};
sdf_tmp_23.concat(&sdf_tmp_30)};
let sdf_tmp_43: SdfBytes = {let sdf_tmp_32: ::std::option::Option<::std::string::String> = ::std::clone::Clone::clone(&(v192.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message3_key));
match sdf_tmp_32 {::std::option::Option::Some(v196) => {{let sdf_tmp_37: SdfBytes = {let sdf_tmp_34: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_33: ::std::string::String = ::std::clone::Clone::clone(&(v196));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_33)};
match sdf_tmp_34 {::std::result::Result::Ok(v197) => {{let sdf_tmp_35: SdfBytes = ::std::clone::Clone::clone(&(v197)); sdf_tmp_35}},
::std::result::Result::Err(v198) => {return {let sdf_tmp_36: ::std::string::String = ::std::clone::Clone::clone(&(v198));
::std::result::Result::Err(sdf_tmp_36)};(); unreachable!("SDF noncompletion")},
}}; sdf_tmp_37}},
::std::option::Option::None => {{let sdf_tmp_42: SdfBytes = {let sdf_tmp_38: u8 = 110u8;
let sdf_tmp_39: u8 = 117u8;
let sdf_tmp_40: u8 = 108u8;
let sdf_tmp_41: u8 = 108u8;
SdfBytes::new(vec![sdf_tmp_38,sdf_tmp_39,sdf_tmp_40,sdf_tmp_41])}; sdf_tmp_42}},
}};
sdf_tmp_31.concat(&sdf_tmp_43)};
let sdf_tmp_46: SdfBytes = {let sdf_tmp_45: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_45])};
sdf_tmp_44.concat(&sdf_tmp_46)};
let sdf_tmp_60: SdfBytes = {let sdf_tmp_48: u8 = 34u8;
let sdf_tmp_49: u8 = 97u8;
let sdf_tmp_50: u8 = 114u8;
let sdf_tmp_51: u8 = 103u8;
let sdf_tmp_52: u8 = 117u8;
let sdf_tmp_53: u8 = 109u8;
let sdf_tmp_54: u8 = 101u8;
let sdf_tmp_55: u8 = 110u8;
let sdf_tmp_56: u8 = 116u8;
let sdf_tmp_57: u8 = 115u8;
let sdf_tmp_58: u8 = 34u8;
let sdf_tmp_59: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_48,sdf_tmp_49,sdf_tmp_50,sdf_tmp_51,sdf_tmp_52,sdf_tmp_53,sdf_tmp_54,sdf_tmp_55,sdf_tmp_56,sdf_tmp_57,sdf_tmp_58,sdf_tmp_59])};
sdf_tmp_47.concat(&sdf_tmp_60)};
let sdf_tmp_82: SdfBytes = {let mut v199: SdfBytes = {let sdf_tmp_62: u8 = 91u8;
SdfBytes::new(vec![sdf_tmp_62])};let mut v202: bool = true;{let sdf_tmp_63: ::std::vec::Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg> = ::std::clone::Clone::clone(&(v192.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message9_arguments));
let mut sdf_tmp_76 = sdf_tmp_63.into_iter(); 'sdf_loop_201: loop {let v200 = match sdf_tmp_76.next() {Some(sdf_tmp_77)=>sdf_tmp_77,None=>break 'sdf_loop_201};{v199 = {let sdf_tmp_70: SdfBytes = {let sdf_tmp_64: SdfBytes = ::std::clone::Clone::clone(&(v199));
let sdf_tmp_69: SdfBytes = {let sdf_tmp_65: bool = ::std::clone::Clone::clone(&(v202));
if sdf_tmp_65 {{let sdf_tmp_66: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_66}} else {{let sdf_tmp_68: SdfBytes = {let sdf_tmp_67: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_67])}; sdf_tmp_68}}};
sdf_tmp_64.concat(&sdf_tmp_69)};
let sdf_tmp_75: SdfBytes = {let sdf_tmp_72: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_71: SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg = ::std::clone::Clone::clone(&(v200));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125_sdf_shared(&sdf_tmp_71,v193)};
match sdf_tmp_72 {::std::result::Result::Ok(v203) => {{let sdf_tmp_73: SdfBytes = ::std::clone::Clone::clone(&(v203)); sdf_tmp_73}},
::std::result::Result::Err(v204) => {return {let sdf_tmp_74: ::std::string::String = ::std::clone::Clone::clone(&(v204));
::std::result::Result::Err(sdf_tmp_74)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_70.concat(&sdf_tmp_75)};v202 = false;()};};};{let sdf_tmp_81: SdfBytes = {let sdf_tmp_78: SdfBytes = ::std::clone::Clone::clone(&(v199));
let sdf_tmp_80: SdfBytes = {let sdf_tmp_79: u8 = 93u8;
SdfBytes::new(vec![sdf_tmp_79])};
sdf_tmp_78.concat(&sdf_tmp_80)}; sdf_tmp_81}};
sdf_tmp_61.concat(&sdf_tmp_82)};
let sdf_tmp_85: SdfBytes = {let sdf_tmp_84: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_84])};
sdf_tmp_83.concat(&sdf_tmp_85)};
::std::result::Result::Ok(sdf_tmp_86)}; sdf_tmp_87}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146(v206: SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label,v207: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146_sdf_shared(&v206,&v207)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146_sdf_shared(v206: &SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label,v207: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_52: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_51: SdfBytes = {let sdf_tmp_48: SdfBytes = {let sdf_tmp_35: SdfBytes = {let sdf_tmp_23: SdfBytes = {let sdf_tmp_20: SdfBytes = {let sdf_tmp_14: SdfBytes = {let sdf_tmp_1: SdfBytes = {let sdf_tmp_0: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_0])};
let sdf_tmp_13: SdfBytes = {let sdf_tmp_2: u8 = 34u8;
let sdf_tmp_3: u8 = 108u8;
let sdf_tmp_4: u8 = 111u8;
let sdf_tmp_5: u8 = 99u8;
let sdf_tmp_6: u8 = 97u8;
let sdf_tmp_7: u8 = 116u8;
let sdf_tmp_8: u8 = 105u8;
let sdf_tmp_9: u8 = 111u8;
let sdf_tmp_10: u8 = 110u8;
let sdf_tmp_11: u8 = 34u8;
let sdf_tmp_12: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_2,sdf_tmp_3,sdf_tmp_4,sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8,sdf_tmp_9,sdf_tmp_10,sdf_tmp_11,sdf_tmp_12])};
sdf_tmp_1.concat(&sdf_tmp_13)};
let sdf_tmp_19: SdfBytes = {let sdf_tmp_16: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_15: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = ::std::clone::Clone::clone(&(v206.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label8_location));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103_sdf_shared(&sdf_tmp_15,v207)};
match sdf_tmp_16 {::std::result::Result::Ok(v208) => {{let sdf_tmp_17: SdfBytes = ::std::clone::Clone::clone(&(v208)); sdf_tmp_17}},
::std::result::Result::Err(v209) => {return {let sdf_tmp_18: ::std::string::String = ::std::clone::Clone::clone(&(v209));
::std::result::Result::Err(sdf_tmp_18)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_14.concat(&sdf_tmp_19)};
let sdf_tmp_22: SdfBytes = {let sdf_tmp_21: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_21])};
sdf_tmp_20.concat(&sdf_tmp_22)};
let sdf_tmp_34: SdfBytes = {let sdf_tmp_24: u8 = 34u8;
let sdf_tmp_25: u8 = 109u8;
let sdf_tmp_26: u8 = 101u8;
let sdf_tmp_27: u8 = 115u8;
let sdf_tmp_28: u8 = 115u8;
let sdf_tmp_29: u8 = 97u8;
let sdf_tmp_30: u8 = 103u8;
let sdf_tmp_31: u8 = 101u8;
let sdf_tmp_32: u8 = 34u8;
let sdf_tmp_33: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_24,sdf_tmp_25,sdf_tmp_26,sdf_tmp_27,sdf_tmp_28,sdf_tmp_29,sdf_tmp_30,sdf_tmp_31,sdf_tmp_32,sdf_tmp_33])};
sdf_tmp_23.concat(&sdf_tmp_34)};
let sdf_tmp_47: SdfBytes = {let sdf_tmp_36: ::std::option::Option<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message> = ::std::clone::Clone::clone(&(v206.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label7_message));
match sdf_tmp_36 {::std::option::Option::Some(v210) => {{let sdf_tmp_41: SdfBytes = {let sdf_tmp_38: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_37: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message = ::std::clone::Clone::clone(&(v210));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132_sdf_shared(&sdf_tmp_37,v207)};
match sdf_tmp_38 {::std::result::Result::Ok(v211) => {{let sdf_tmp_39: SdfBytes = ::std::clone::Clone::clone(&(v211)); sdf_tmp_39}},
::std::result::Result::Err(v212) => {return {let sdf_tmp_40: ::std::string::String = ::std::clone::Clone::clone(&(v212));
::std::result::Result::Err(sdf_tmp_40)};(); unreachable!("SDF noncompletion")},
}}; sdf_tmp_41}},
::std::option::Option::None => {{let sdf_tmp_46: SdfBytes = {let sdf_tmp_42: u8 = 110u8;
let sdf_tmp_43: u8 = 117u8;
let sdf_tmp_44: u8 = 108u8;
let sdf_tmp_45: u8 = 108u8;
SdfBytes::new(vec![sdf_tmp_42,sdf_tmp_43,sdf_tmp_44,sdf_tmp_45])}; sdf_tmp_46}},
}};
sdf_tmp_35.concat(&sdf_tmp_47)};
let sdf_tmp_50: SdfBytes = {let sdf_tmp_49: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_49])};
sdf_tmp_48.concat(&sdf_tmp_50)};
::std::result::Result::Ok(sdf_tmp_51)}; sdf_tmp_52}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154(v214: SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit,v215: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154_sdf_shared(&v214,&v215)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154_sdf_shared(v214: &SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit,v215: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_49: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_48: SdfBytes = {let sdf_tmp_45: SdfBytes = {let sdf_tmp_39: SdfBytes = {let sdf_tmp_23: SdfBytes = {let sdf_tmp_20: SdfBytes = {let sdf_tmp_14: SdfBytes = {let sdf_tmp_1: SdfBytes = {let sdf_tmp_0: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_0])};
let sdf_tmp_13: SdfBytes = {let sdf_tmp_2: u8 = 34u8;
let sdf_tmp_3: u8 = 108u8;
let sdf_tmp_4: u8 = 111u8;
let sdf_tmp_5: u8 = 99u8;
let sdf_tmp_6: u8 = 97u8;
let sdf_tmp_7: u8 = 116u8;
let sdf_tmp_8: u8 = 105u8;
let sdf_tmp_9: u8 = 111u8;
let sdf_tmp_10: u8 = 110u8;
let sdf_tmp_11: u8 = 34u8;
let sdf_tmp_12: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_2,sdf_tmp_3,sdf_tmp_4,sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8,sdf_tmp_9,sdf_tmp_10,sdf_tmp_11,sdf_tmp_12])};
sdf_tmp_1.concat(&sdf_tmp_13)};
let sdf_tmp_19: SdfBytes = {let sdf_tmp_16: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_15: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = ::std::clone::Clone::clone(&(v214.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit8_location));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103_sdf_shared(&sdf_tmp_15,v215)};
match sdf_tmp_16 {::std::result::Result::Ok(v216) => {{let sdf_tmp_17: SdfBytes = ::std::clone::Clone::clone(&(v216)); sdf_tmp_17}},
::std::result::Result::Err(v217) => {return {let sdf_tmp_18: ::std::string::String = ::std::clone::Clone::clone(&(v217));
::std::result::Result::Err(sdf_tmp_18)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_14.concat(&sdf_tmp_19)};
let sdf_tmp_22: SdfBytes = {let sdf_tmp_21: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_21])};
sdf_tmp_20.concat(&sdf_tmp_22)};
let sdf_tmp_38: SdfBytes = {let sdf_tmp_24: u8 = 34u8;
let sdf_tmp_25: u8 = 114u8;
let sdf_tmp_26: u8 = 101u8;
let sdf_tmp_27: u8 = 112u8;
let sdf_tmp_28: u8 = 108u8;
let sdf_tmp_29: u8 = 97u8;
let sdf_tmp_30: u8 = 99u8;
let sdf_tmp_31: u8 = 101u8;
let sdf_tmp_32: u8 = 109u8;
let sdf_tmp_33: u8 = 101u8;
let sdf_tmp_34: u8 = 110u8;
let sdf_tmp_35: u8 = 116u8;
let sdf_tmp_36: u8 = 34u8;
let sdf_tmp_37: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_24,sdf_tmp_25,sdf_tmp_26,sdf_tmp_27,sdf_tmp_28,sdf_tmp_29,sdf_tmp_30,sdf_tmp_31,sdf_tmp_32,sdf_tmp_33,sdf_tmp_34,sdf_tmp_35,sdf_tmp_36,sdf_tmp_37])};
sdf_tmp_23.concat(&sdf_tmp_38)};
let sdf_tmp_44: SdfBytes = {let sdf_tmp_41: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_40: ::std::string::String = ::std::clone::Clone::clone(&(v214.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit11_replacement));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_40)};
match sdf_tmp_41 {::std::result::Result::Ok(v218) => {{let sdf_tmp_42: SdfBytes = ::std::clone::Clone::clone(&(v218)); sdf_tmp_42}},
::std::result::Result::Err(v219) => {return {let sdf_tmp_43: ::std::string::String = ::std::clone::Clone::clone(&(v219));
::std::result::Result::Err(sdf_tmp_43)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_39.concat(&sdf_tmp_44)};
let sdf_tmp_47: SdfBytes = {let sdf_tmp_46: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_46])};
sdf_tmp_45.concat(&sdf_tmp_47)};
::std::result::Result::Ok(sdf_tmp_48)}; sdf_tmp_49}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161(v221: SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix,v222: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161_sdf_shared(&v221,&v222)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161_sdf_shared(v221: &SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix,v222: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_58: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_57: SdfBytes = {let sdf_tmp_54: SdfBytes = {let sdf_tmp_32: SdfBytes = {let sdf_tmp_22: SdfBytes = {let sdf_tmp_19: SdfBytes = {let sdf_tmp_13: SdfBytes = {let sdf_tmp_1: SdfBytes = {let sdf_tmp_0: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_0])};
let sdf_tmp_12: SdfBytes = {let sdf_tmp_2: u8 = 34u8;
let sdf_tmp_3: u8 = 109u8;
let sdf_tmp_4: u8 = 101u8;
let sdf_tmp_5: u8 = 115u8;
let sdf_tmp_6: u8 = 115u8;
let sdf_tmp_7: u8 = 97u8;
let sdf_tmp_8: u8 = 103u8;
let sdf_tmp_9: u8 = 101u8;
let sdf_tmp_10: u8 = 34u8;
let sdf_tmp_11: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_2,sdf_tmp_3,sdf_tmp_4,sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8,sdf_tmp_9,sdf_tmp_10,sdf_tmp_11])};
sdf_tmp_1.concat(&sdf_tmp_12)};
let sdf_tmp_18: SdfBytes = {let sdf_tmp_15: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_14: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message = ::std::clone::Clone::clone(&(v221.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix7_message));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132_sdf_shared(&sdf_tmp_14,v222)};
match sdf_tmp_15 {::std::result::Result::Ok(v223) => {{let sdf_tmp_16: SdfBytes = ::std::clone::Clone::clone(&(v223)); sdf_tmp_16}},
::std::result::Result::Err(v224) => {return {let sdf_tmp_17: ::std::string::String = ::std::clone::Clone::clone(&(v224));
::std::result::Result::Err(sdf_tmp_17)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_13.concat(&sdf_tmp_18)};
let sdf_tmp_21: SdfBytes = {let sdf_tmp_20: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_20])};
sdf_tmp_19.concat(&sdf_tmp_21)};
let sdf_tmp_31: SdfBytes = {let sdf_tmp_23: u8 = 34u8;
let sdf_tmp_24: u8 = 101u8;
let sdf_tmp_25: u8 = 100u8;
let sdf_tmp_26: u8 = 105u8;
let sdf_tmp_27: u8 = 116u8;
let sdf_tmp_28: u8 = 115u8;
let sdf_tmp_29: u8 = 34u8;
let sdf_tmp_30: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_23,sdf_tmp_24,sdf_tmp_25,sdf_tmp_26,sdf_tmp_27,sdf_tmp_28,sdf_tmp_29,sdf_tmp_30])};
sdf_tmp_22.concat(&sdf_tmp_31)};
let sdf_tmp_53: SdfBytes = {let mut v225: SdfBytes = {let sdf_tmp_33: u8 = 91u8;
SdfBytes::new(vec![sdf_tmp_33])};let mut v228: bool = true;{let sdf_tmp_34: ::std::vec::Vec<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit> = ::std::clone::Clone::clone(&(v221.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix5_edits));
let mut sdf_tmp_47 = sdf_tmp_34.into_iter(); 'sdf_loop_227: loop {let v226 = match sdf_tmp_47.next() {Some(sdf_tmp_48)=>sdf_tmp_48,None=>break 'sdf_loop_227};{v225 = {let sdf_tmp_41: SdfBytes = {let sdf_tmp_35: SdfBytes = ::std::clone::Clone::clone(&(v225));
let sdf_tmp_40: SdfBytes = {let sdf_tmp_36: bool = ::std::clone::Clone::clone(&(v228));
if sdf_tmp_36 {{let sdf_tmp_37: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_37}} else {{let sdf_tmp_39: SdfBytes = {let sdf_tmp_38: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_38])}; sdf_tmp_39}}};
sdf_tmp_35.concat(&sdf_tmp_40)};
let sdf_tmp_46: SdfBytes = {let sdf_tmp_43: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_42: SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit = ::std::clone::Clone::clone(&(v226));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154_sdf_shared(&sdf_tmp_42,v222)};
match sdf_tmp_43 {::std::result::Result::Ok(v229) => {{let sdf_tmp_44: SdfBytes = ::std::clone::Clone::clone(&(v229)); sdf_tmp_44}},
::std::result::Result::Err(v230) => {return {let sdf_tmp_45: ::std::string::String = ::std::clone::Clone::clone(&(v230));
::std::result::Result::Err(sdf_tmp_45)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_41.concat(&sdf_tmp_46)};v228 = false;()};};};{let sdf_tmp_52: SdfBytes = {let sdf_tmp_49: SdfBytes = ::std::clone::Clone::clone(&(v225));
let sdf_tmp_51: SdfBytes = {let sdf_tmp_50: u8 = 93u8;
SdfBytes::new(vec![sdf_tmp_50])};
sdf_tmp_49.concat(&sdf_tmp_51)}; sdf_tmp_52}};
sdf_tmp_32.concat(&sdf_tmp_53)};
let sdf_tmp_56: SdfBytes = {let sdf_tmp_55: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_55])};
sdf_tmp_54.concat(&sdf_tmp_56)};
::std::result::Result::Ok(sdf_tmp_57)}; sdf_tmp_58}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172(v232: SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic,v233: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172_sdf_shared(&v232,&v233)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172_sdf_shared(v232: &SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic,v233: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_204: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_203: SdfBytes = {let sdf_tmp_200: SdfBytes = {let sdf_tmp_178: SdfBytes = {let sdf_tmp_168: SdfBytes = {let sdf_tmp_165: SdfBytes = {let sdf_tmp_143: SdfBytes = {let sdf_tmp_133: SdfBytes = {let sdf_tmp_130: SdfBytes = {let sdf_tmp_108: SdfBytes = {let sdf_tmp_97: SdfBytes = {let sdf_tmp_94: SdfBytes = {let sdf_tmp_81: SdfBytes = {let sdf_tmp_69: SdfBytes = {let sdf_tmp_66: SdfBytes = {let sdf_tmp_60: SdfBytes = {let sdf_tmp_48: SdfBytes = {let sdf_tmp_45: SdfBytes = {let sdf_tmp_32: SdfBytes = {let sdf_tmp_23: SdfBytes = {let sdf_tmp_20: SdfBytes = {let sdf_tmp_14: SdfBytes = {let sdf_tmp_1: SdfBytes = {let sdf_tmp_0: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_0])};
let sdf_tmp_13: SdfBytes = {let sdf_tmp_2: u8 = 34u8;
let sdf_tmp_3: u8 = 115u8;
let sdf_tmp_4: u8 = 101u8;
let sdf_tmp_5: u8 = 118u8;
let sdf_tmp_6: u8 = 101u8;
let sdf_tmp_7: u8 = 114u8;
let sdf_tmp_8: u8 = 105u8;
let sdf_tmp_9: u8 = 116u8;
let sdf_tmp_10: u8 = 121u8;
let sdf_tmp_11: u8 = 34u8;
let sdf_tmp_12: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_2,sdf_tmp_3,sdf_tmp_4,sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8,sdf_tmp_9,sdf_tmp_10,sdf_tmp_11,sdf_tmp_12])};
sdf_tmp_1.concat(&sdf_tmp_13)};
let sdf_tmp_19: SdfBytes = {let sdf_tmp_16: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_15: ::std::string::String = ::std::clone::Clone::clone(&(v232.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic8_severity));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_15)};
match sdf_tmp_16 {::std::result::Result::Ok(v234) => {{let sdf_tmp_17: SdfBytes = ::std::clone::Clone::clone(&(v234)); sdf_tmp_17}},
::std::result::Result::Err(v235) => {return {let sdf_tmp_18: ::std::string::String = ::std::clone::Clone::clone(&(v235));
::std::result::Result::Err(sdf_tmp_18)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_14.concat(&sdf_tmp_19)};
let sdf_tmp_22: SdfBytes = {let sdf_tmp_21: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_21])};
sdf_tmp_20.concat(&sdf_tmp_22)};
let sdf_tmp_31: SdfBytes = {let sdf_tmp_24: u8 = 34u8;
let sdf_tmp_25: u8 = 99u8;
let sdf_tmp_26: u8 = 111u8;
let sdf_tmp_27: u8 = 100u8;
let sdf_tmp_28: u8 = 101u8;
let sdf_tmp_29: u8 = 34u8;
let sdf_tmp_30: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_24,sdf_tmp_25,sdf_tmp_26,sdf_tmp_27,sdf_tmp_28,sdf_tmp_29,sdf_tmp_30])};
sdf_tmp_23.concat(&sdf_tmp_31)};
let sdf_tmp_44: SdfBytes = {let sdf_tmp_33: ::std::option::Option<::std::string::String> = ::std::clone::Clone::clone(&(v232.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic4_code));
match sdf_tmp_33 {::std::option::Option::Some(v236) => {{let sdf_tmp_38: SdfBytes = {let sdf_tmp_35: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_34: ::std::string::String = ::std::clone::Clone::clone(&(v236));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_34)};
match sdf_tmp_35 {::std::result::Result::Ok(v237) => {{let sdf_tmp_36: SdfBytes = ::std::clone::Clone::clone(&(v237)); sdf_tmp_36}},
::std::result::Result::Err(v238) => {return {let sdf_tmp_37: ::std::string::String = ::std::clone::Clone::clone(&(v238));
::std::result::Result::Err(sdf_tmp_37)};(); unreachable!("SDF noncompletion")},
}}; sdf_tmp_38}},
::std::option::Option::None => {{let sdf_tmp_43: SdfBytes = {let sdf_tmp_39: u8 = 110u8;
let sdf_tmp_40: u8 = 117u8;
let sdf_tmp_41: u8 = 108u8;
let sdf_tmp_42: u8 = 108u8;
SdfBytes::new(vec![sdf_tmp_39,sdf_tmp_40,sdf_tmp_41,sdf_tmp_42])}; sdf_tmp_43}},
}};
sdf_tmp_32.concat(&sdf_tmp_44)};
let sdf_tmp_47: SdfBytes = {let sdf_tmp_46: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_46])};
sdf_tmp_45.concat(&sdf_tmp_47)};
let sdf_tmp_59: SdfBytes = {let sdf_tmp_49: u8 = 34u8;
let sdf_tmp_50: u8 = 109u8;
let sdf_tmp_51: u8 = 101u8;
let sdf_tmp_52: u8 = 115u8;
let sdf_tmp_53: u8 = 115u8;
let sdf_tmp_54: u8 = 97u8;
let sdf_tmp_55: u8 = 103u8;
let sdf_tmp_56: u8 = 101u8;
let sdf_tmp_57: u8 = 34u8;
let sdf_tmp_58: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_49,sdf_tmp_50,sdf_tmp_51,sdf_tmp_52,sdf_tmp_53,sdf_tmp_54,sdf_tmp_55,sdf_tmp_56,sdf_tmp_57,sdf_tmp_58])};
sdf_tmp_48.concat(&sdf_tmp_59)};
let sdf_tmp_65: SdfBytes = {let sdf_tmp_62: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_61: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message = ::std::clone::Clone::clone(&(v232.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_message));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132_sdf_shared(&sdf_tmp_61,v233)};
match sdf_tmp_62 {::std::result::Result::Ok(v239) => {{let sdf_tmp_63: SdfBytes = ::std::clone::Clone::clone(&(v239)); sdf_tmp_63}},
::std::result::Result::Err(v240) => {return {let sdf_tmp_64: ::std::string::String = ::std::clone::Clone::clone(&(v240));
::std::result::Result::Err(sdf_tmp_64)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_60.concat(&sdf_tmp_65)};
let sdf_tmp_68: SdfBytes = {let sdf_tmp_67: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_67])};
sdf_tmp_66.concat(&sdf_tmp_68)};
let sdf_tmp_80: SdfBytes = {let sdf_tmp_70: u8 = 34u8;
let sdf_tmp_71: u8 = 112u8;
let sdf_tmp_72: u8 = 114u8;
let sdf_tmp_73: u8 = 105u8;
let sdf_tmp_74: u8 = 109u8;
let sdf_tmp_75: u8 = 97u8;
let sdf_tmp_76: u8 = 114u8;
let sdf_tmp_77: u8 = 121u8;
let sdf_tmp_78: u8 = 34u8;
let sdf_tmp_79: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_70,sdf_tmp_71,sdf_tmp_72,sdf_tmp_73,sdf_tmp_74,sdf_tmp_75,sdf_tmp_76,sdf_tmp_77,sdf_tmp_78,sdf_tmp_79])};
sdf_tmp_69.concat(&sdf_tmp_80)};
let sdf_tmp_93: SdfBytes = {let sdf_tmp_82: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location> = ::std::clone::Clone::clone(&(v232.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_primary));
match sdf_tmp_82 {::std::option::Option::Some(v241) => {{let sdf_tmp_87: SdfBytes = {let sdf_tmp_84: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_83: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = ::std::clone::Clone::clone(&(v241));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103_sdf_shared(&sdf_tmp_83,v233)};
match sdf_tmp_84 {::std::result::Result::Ok(v242) => {{let sdf_tmp_85: SdfBytes = ::std::clone::Clone::clone(&(v242)); sdf_tmp_85}},
::std::result::Result::Err(v243) => {return {let sdf_tmp_86: ::std::string::String = ::std::clone::Clone::clone(&(v243));
::std::result::Result::Err(sdf_tmp_86)};(); unreachable!("SDF noncompletion")},
}}; sdf_tmp_87}},
::std::option::Option::None => {{let sdf_tmp_92: SdfBytes = {let sdf_tmp_88: u8 = 110u8;
let sdf_tmp_89: u8 = 117u8;
let sdf_tmp_90: u8 = 108u8;
let sdf_tmp_91: u8 = 108u8;
SdfBytes::new(vec![sdf_tmp_88,sdf_tmp_89,sdf_tmp_90,sdf_tmp_91])}; sdf_tmp_92}},
}};
sdf_tmp_81.concat(&sdf_tmp_93)};
let sdf_tmp_96: SdfBytes = {let sdf_tmp_95: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_95])};
sdf_tmp_94.concat(&sdf_tmp_96)};
let sdf_tmp_107: SdfBytes = {let sdf_tmp_98: u8 = 34u8;
let sdf_tmp_99: u8 = 108u8;
let sdf_tmp_100: u8 = 97u8;
let sdf_tmp_101: u8 = 98u8;
let sdf_tmp_102: u8 = 101u8;
let sdf_tmp_103: u8 = 108u8;
let sdf_tmp_104: u8 = 115u8;
let sdf_tmp_105: u8 = 34u8;
let sdf_tmp_106: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_98,sdf_tmp_99,sdf_tmp_100,sdf_tmp_101,sdf_tmp_102,sdf_tmp_103,sdf_tmp_104,sdf_tmp_105,sdf_tmp_106])};
sdf_tmp_97.concat(&sdf_tmp_107)};
let sdf_tmp_129: SdfBytes = {let mut v244: SdfBytes = {let sdf_tmp_109: u8 = 91u8;
SdfBytes::new(vec![sdf_tmp_109])};let mut v247: bool = true;{let sdf_tmp_110: ::std::vec::Vec<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label> = ::std::clone::Clone::clone(&(v232.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic6_labels));
let mut sdf_tmp_123 = sdf_tmp_110.into_iter(); 'sdf_loop_246: loop {let v245 = match sdf_tmp_123.next() {Some(sdf_tmp_124)=>sdf_tmp_124,None=>break 'sdf_loop_246};{v244 = {let sdf_tmp_117: SdfBytes = {let sdf_tmp_111: SdfBytes = ::std::clone::Clone::clone(&(v244));
let sdf_tmp_116: SdfBytes = {let sdf_tmp_112: bool = ::std::clone::Clone::clone(&(v247));
if sdf_tmp_112 {{let sdf_tmp_113: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_113}} else {{let sdf_tmp_115: SdfBytes = {let sdf_tmp_114: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_114])}; sdf_tmp_115}}};
sdf_tmp_111.concat(&sdf_tmp_116)};
let sdf_tmp_122: SdfBytes = {let sdf_tmp_119: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_118: SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label = ::std::clone::Clone::clone(&(v245));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146_sdf_shared(&sdf_tmp_118,v233)};
match sdf_tmp_119 {::std::result::Result::Ok(v248) => {{let sdf_tmp_120: SdfBytes = ::std::clone::Clone::clone(&(v248)); sdf_tmp_120}},
::std::result::Result::Err(v249) => {return {let sdf_tmp_121: ::std::string::String = ::std::clone::Clone::clone(&(v249));
::std::result::Result::Err(sdf_tmp_121)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_117.concat(&sdf_tmp_122)};v247 = false;()};};};{let sdf_tmp_128: SdfBytes = {let sdf_tmp_125: SdfBytes = ::std::clone::Clone::clone(&(v244));
let sdf_tmp_127: SdfBytes = {let sdf_tmp_126: u8 = 93u8;
SdfBytes::new(vec![sdf_tmp_126])};
sdf_tmp_125.concat(&sdf_tmp_127)}; sdf_tmp_128}};
sdf_tmp_108.concat(&sdf_tmp_129)};
let sdf_tmp_132: SdfBytes = {let sdf_tmp_131: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_131])};
sdf_tmp_130.concat(&sdf_tmp_132)};
let sdf_tmp_142: SdfBytes = {let sdf_tmp_134: u8 = 34u8;
let sdf_tmp_135: u8 = 110u8;
let sdf_tmp_136: u8 = 111u8;
let sdf_tmp_137: u8 = 116u8;
let sdf_tmp_138: u8 = 101u8;
let sdf_tmp_139: u8 = 115u8;
let sdf_tmp_140: u8 = 34u8;
let sdf_tmp_141: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_134,sdf_tmp_135,sdf_tmp_136,sdf_tmp_137,sdf_tmp_138,sdf_tmp_139,sdf_tmp_140,sdf_tmp_141])};
sdf_tmp_133.concat(&sdf_tmp_142)};
let sdf_tmp_164: SdfBytes = {let mut v250: SdfBytes = {let sdf_tmp_144: u8 = 91u8;
SdfBytes::new(vec![sdf_tmp_144])};let mut v253: bool = true;{let sdf_tmp_145: ::std::vec::Vec<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message> = ::std::clone::Clone::clone(&(v232.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_notes));
let mut sdf_tmp_158 = sdf_tmp_145.into_iter(); 'sdf_loop_252: loop {let v251 = match sdf_tmp_158.next() {Some(sdf_tmp_159)=>sdf_tmp_159,None=>break 'sdf_loop_252};{v250 = {let sdf_tmp_152: SdfBytes = {let sdf_tmp_146: SdfBytes = ::std::clone::Clone::clone(&(v250));
let sdf_tmp_151: SdfBytes = {let sdf_tmp_147: bool = ::std::clone::Clone::clone(&(v253));
if sdf_tmp_147 {{let sdf_tmp_148: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_148}} else {{let sdf_tmp_150: SdfBytes = {let sdf_tmp_149: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_149])}; sdf_tmp_150}}};
sdf_tmp_146.concat(&sdf_tmp_151)};
let sdf_tmp_157: SdfBytes = {let sdf_tmp_154: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_153: SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message = ::std::clone::Clone::clone(&(v251));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132_sdf_shared(&sdf_tmp_153,v233)};
match sdf_tmp_154 {::std::result::Result::Ok(v254) => {{let sdf_tmp_155: SdfBytes = ::std::clone::Clone::clone(&(v254)); sdf_tmp_155}},
::std::result::Result::Err(v255) => {return {let sdf_tmp_156: ::std::string::String = ::std::clone::Clone::clone(&(v255));
::std::result::Result::Err(sdf_tmp_156)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_152.concat(&sdf_tmp_157)};v253 = false;()};};};{let sdf_tmp_163: SdfBytes = {let sdf_tmp_160: SdfBytes = ::std::clone::Clone::clone(&(v250));
let sdf_tmp_162: SdfBytes = {let sdf_tmp_161: u8 = 93u8;
SdfBytes::new(vec![sdf_tmp_161])};
sdf_tmp_160.concat(&sdf_tmp_162)}; sdf_tmp_163}};
sdf_tmp_143.concat(&sdf_tmp_164)};
let sdf_tmp_167: SdfBytes = {let sdf_tmp_166: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_166])};
sdf_tmp_165.concat(&sdf_tmp_167)};
let sdf_tmp_177: SdfBytes = {let sdf_tmp_169: u8 = 34u8;
let sdf_tmp_170: u8 = 102u8;
let sdf_tmp_171: u8 = 105u8;
let sdf_tmp_172: u8 = 120u8;
let sdf_tmp_173: u8 = 101u8;
let sdf_tmp_174: u8 = 115u8;
let sdf_tmp_175: u8 = 34u8;
let sdf_tmp_176: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_169,sdf_tmp_170,sdf_tmp_171,sdf_tmp_172,sdf_tmp_173,sdf_tmp_174,sdf_tmp_175,sdf_tmp_176])};
sdf_tmp_168.concat(&sdf_tmp_177)};
let sdf_tmp_199: SdfBytes = {let mut v256: SdfBytes = {let sdf_tmp_179: u8 = 91u8;
SdfBytes::new(vec![sdf_tmp_179])};let mut v259: bool = true;{let sdf_tmp_180: ::std::vec::Vec<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix> = ::std::clone::Clone::clone(&(v232.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_fixes));
let mut sdf_tmp_193 = sdf_tmp_180.into_iter(); 'sdf_loop_258: loop {let v257 = match sdf_tmp_193.next() {Some(sdf_tmp_194)=>sdf_tmp_194,None=>break 'sdf_loop_258};{v256 = {let sdf_tmp_187: SdfBytes = {let sdf_tmp_181: SdfBytes = ::std::clone::Clone::clone(&(v256));
let sdf_tmp_186: SdfBytes = {let sdf_tmp_182: bool = ::std::clone::Clone::clone(&(v259));
if sdf_tmp_182 {{let sdf_tmp_183: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_183}} else {{let sdf_tmp_185: SdfBytes = {let sdf_tmp_184: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_184])}; sdf_tmp_185}}};
sdf_tmp_181.concat(&sdf_tmp_186)};
let sdf_tmp_192: SdfBytes = {let sdf_tmp_189: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_188: SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix = ::std::clone::Clone::clone(&(v257));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161_sdf_shared(&sdf_tmp_188,v233)};
match sdf_tmp_189 {::std::result::Result::Ok(v260) => {{let sdf_tmp_190: SdfBytes = ::std::clone::Clone::clone(&(v260)); sdf_tmp_190}},
::std::result::Result::Err(v261) => {return {let sdf_tmp_191: ::std::string::String = ::std::clone::Clone::clone(&(v261));
::std::result::Result::Err(sdf_tmp_191)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_187.concat(&sdf_tmp_192)};v259 = false;()};};};{let sdf_tmp_198: SdfBytes = {let sdf_tmp_195: SdfBytes = ::std::clone::Clone::clone(&(v256));
let sdf_tmp_197: SdfBytes = {let sdf_tmp_196: u8 = 93u8;
SdfBytes::new(vec![sdf_tmp_196])};
sdf_tmp_195.concat(&sdf_tmp_197)}; sdf_tmp_198}};
sdf_tmp_178.concat(&sdf_tmp_199)};
let sdf_tmp_202: SdfBytes = {let sdf_tmp_201: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_201])};
sdf_tmp_200.concat(&sdf_tmp_202)};
::std::result::Result::Ok(sdf_tmp_203)}; sdf_tmp_204}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203(v263: SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v264: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203_sdf_shared(&v263,&v264)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203_sdf_shared(v263: &SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v264: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_43: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_42: SdfBytes = {let sdf_tmp_39: SdfBytes = {let sdf_tmp_17: SdfBytes = {let sdf_tmp_1: SdfBytes = {let sdf_tmp_0: u8 = 123u8;
SdfBytes::new(vec![sdf_tmp_0])};
let sdf_tmp_16: SdfBytes = {let sdf_tmp_2: u8 = 34u8;
let sdf_tmp_3: u8 = 100u8;
let sdf_tmp_4: u8 = 105u8;
let sdf_tmp_5: u8 = 97u8;
let sdf_tmp_6: u8 = 103u8;
let sdf_tmp_7: u8 = 110u8;
let sdf_tmp_8: u8 = 111u8;
let sdf_tmp_9: u8 = 115u8;
let sdf_tmp_10: u8 = 116u8;
let sdf_tmp_11: u8 = 105u8;
let sdf_tmp_12: u8 = 99u8;
let sdf_tmp_13: u8 = 115u8;
let sdf_tmp_14: u8 = 34u8;
let sdf_tmp_15: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_2,sdf_tmp_3,sdf_tmp_4,sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8,sdf_tmp_9,sdf_tmp_10,sdf_tmp_11,sdf_tmp_12,sdf_tmp_13,sdf_tmp_14,sdf_tmp_15])};
sdf_tmp_1.concat(&sdf_tmp_16)};
let sdf_tmp_38: SdfBytes = {let mut v265: SdfBytes = {let sdf_tmp_18: u8 = 91u8;
SdfBytes::new(vec![sdf_tmp_18])};let mut v268: bool = true;{let sdf_tmp_19: ::std::vec::Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic> = ::std::clone::Clone::clone(&(v263.MM2_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet11_diagnostics));
let mut sdf_tmp_32 = sdf_tmp_19.into_iter(); 'sdf_loop_267: loop {let v266 = match sdf_tmp_32.next() {Some(sdf_tmp_33)=>sdf_tmp_33,None=>break 'sdf_loop_267};{v265 = {let sdf_tmp_26: SdfBytes = {let sdf_tmp_20: SdfBytes = ::std::clone::Clone::clone(&(v265));
let sdf_tmp_25: SdfBytes = {let sdf_tmp_21: bool = ::std::clone::Clone::clone(&(v268));
if sdf_tmp_21 {{let sdf_tmp_22: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_22}} else {{let sdf_tmp_24: SdfBytes = {let sdf_tmp_23: u8 = 44u8;
SdfBytes::new(vec![sdf_tmp_23])}; sdf_tmp_24}}};
sdf_tmp_20.concat(&sdf_tmp_25)};
let sdf_tmp_31: SdfBytes = {let sdf_tmp_28: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_27: SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic = ::std::clone::Clone::clone(&(v266));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172_sdf_shared(&sdf_tmp_27,v264)};
match sdf_tmp_28 {::std::result::Result::Ok(v269) => {{let sdf_tmp_29: SdfBytes = ::std::clone::Clone::clone(&(v269)); sdf_tmp_29}},
::std::result::Result::Err(v270) => {return {let sdf_tmp_30: ::std::string::String = ::std::clone::Clone::clone(&(v270));
::std::result::Result::Err(sdf_tmp_30)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_26.concat(&sdf_tmp_31)};v268 = false;()};};};{let sdf_tmp_37: SdfBytes = {let sdf_tmp_34: SdfBytes = ::std::clone::Clone::clone(&(v265));
let sdf_tmp_36: SdfBytes = {let sdf_tmp_35: u8 = 93u8;
SdfBytes::new(vec![sdf_tmp_35])};
sdf_tmp_34.concat(&sdf_tmp_36)}; sdf_tmp_37}};
sdf_tmp_17.concat(&sdf_tmp_38)};
let sdf_tmp_41: SdfBytes = {let sdf_tmp_40: u8 = 125u8;
SdfBytes::new(vec![sdf_tmp_40])};
sdf_tmp_39.concat(&sdf_tmp_41)};
::std::result::Result::Ok(sdf_tmp_42)}; sdf_tmp_43}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212(v272: SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v273: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212_sdf_shared(&v272,&v273)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212_sdf_shared(v272: &SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v273: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_4: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_3: SdfBytes = {let sdf_tmp_0: ::std::result::Result<SdfBytes,::std::string::String> = {SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203_sdf_shared(v272,v273)};
match sdf_tmp_0 {::std::result::Result::Ok(v274) => {{let sdf_tmp_1: SdfBytes = ::std::clone::Clone::clone(&(v274)); sdf_tmp_1}},
::std::result::Result::Err(v275) => {return {let sdf_tmp_2: ::std::string::String = ::std::clone::Clone::clone(&(v275));
::std::result::Result::Err(sdf_tmp_2)};(); unreachable!("SDF noncompletion")},
}};
::std::result::Result::Ok(sdf_tmp_3)}; sdf_tmp_4}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(v277: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v278: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217_sdf_shared(&v277,&v278)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217_sdf_shared(v277: &provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,v278: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{let v279: SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 = {let sdf_tmp_0: ::std::result::Result<SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72,::std::string::String> = {SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78_sdf_shared(v277,v278)};
match sdf_tmp_0 {::std::result::Result::Ok(v280) => {{let sdf_tmp_1: SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72 = ::std::clone::Clone::clone(&(v280)); sdf_tmp_1}},
::std::result::Result::Err(v281) => {return {let sdf_tmp_2: ::std::string::String = ::std::clone::Clone::clone(&(v281));
::std::result::Result::Err(sdf_tmp_2)};(); unreachable!("SDF noncompletion")},
}};{let sdf_tmp_73: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_72: SdfBytes = {let sdf_tmp_60: SdfBytes = {let sdf_tmp_16: SdfBytes = {let sdf_tmp_9: SdfBytes = {let sdf_tmp_3: u8 = 32u8;
let sdf_tmp_4: u8 = 32u8;
let sdf_tmp_5: u8 = 45u8;
let sdf_tmp_6: u8 = 45u8;
let sdf_tmp_7: u8 = 62u8;
let sdf_tmp_8: u8 = 32u8;
SdfBytes::new(vec![sdf_tmp_3,sdf_tmp_4,sdf_tmp_5,sdf_tmp_6,sdf_tmp_7,sdf_tmp_8])};
let sdf_tmp_15: SdfBytes = {let sdf_tmp_12: ::std::result::Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_10: ::std::string::String = ::std::clone::Clone::clone(&(v279.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location6_source));
let sdf_tmp_11: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(sdf_tmp_10,sdf_tmp_11)};
match sdf_tmp_12 {::std::result::Result::Ok(v282) => {{let sdf_tmp_13: SdfBytes = ::std::clone::Clone::clone(&(v282)); sdf_tmp_13}},
::std::result::Result::Err(v283) => {return {let sdf_tmp_14: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_14)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_9.concat(&sdf_tmp_15)};
let sdf_tmp_59: SdfBytes = {let sdf_tmp_17: ::std::option::Option<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange> = ::std::clone::Clone::clone(&(v279.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location4_text));
match sdf_tmp_17 {::std::option::Option::Some(v288) => {{let sdf_tmp_34: SdfBytes = {let sdf_tmp_28: SdfBytes = {let sdf_tmp_25: SdfBytes = {let sdf_tmp_19: SdfBytes = {let sdf_tmp_18: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_18])};
let sdf_tmp_24: SdfBytes = {let sdf_tmp_21: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_20: u64 = ::std::clone::Clone::clone(&(v288.MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange5_start.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position4_line));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(sdf_tmp_20)};
match sdf_tmp_21 {::std::result::Result::Ok(v289) => {{let sdf_tmp_22: SdfBytes = ::std::clone::Clone::clone(&(v289)); sdf_tmp_22}},
::std::result::Result::Err(v290) => {return {let sdf_tmp_23: ::std::string::String = ::std::clone::Clone::clone(&(v290));
::std::result::Result::Err(sdf_tmp_23)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_19.concat(&sdf_tmp_24)};
let sdf_tmp_27: SdfBytes = {let sdf_tmp_26: u8 = 58u8;
SdfBytes::new(vec![sdf_tmp_26])};
sdf_tmp_25.concat(&sdf_tmp_27)};
let sdf_tmp_33: SdfBytes = {let sdf_tmp_30: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_29: u64 = ::std::clone::Clone::clone(&(v288.MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange5_start.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_column));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(sdf_tmp_29)};
match sdf_tmp_30 {::std::result::Result::Ok(v291) => {{let sdf_tmp_31: SdfBytes = ::std::clone::Clone::clone(&(v291)); sdf_tmp_31}},
::std::result::Result::Err(v292) => {return {let sdf_tmp_32: ::std::string::String = ::std::clone::Clone::clone(&(v292));
::std::result::Result::Err(sdf_tmp_32)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_28.concat(&sdf_tmp_33)}; sdf_tmp_34}},
::std::option::Option::None => {{let sdf_tmp_58: SdfBytes = {let sdf_tmp_52: SdfBytes = {let sdf_tmp_48: SdfBytes = {let sdf_tmp_42: SdfBytes = {let sdf_tmp_35: u8 = 58u8;
let sdf_tmp_36: u8 = 98u8;
let sdf_tmp_37: u8 = 121u8;
let sdf_tmp_38: u8 = 116u8;
let sdf_tmp_39: u8 = 101u8;
let sdf_tmp_40: u8 = 115u8;
let sdf_tmp_41: u8 = 32u8;
SdfBytes::new(vec![sdf_tmp_35,sdf_tmp_36,sdf_tmp_37,sdf_tmp_38,sdf_tmp_39,sdf_tmp_40,sdf_tmp_41])};
let sdf_tmp_47: SdfBytes = {let sdf_tmp_44: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_43: u64 = ::std::clone::Clone::clone(&(v279.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_start));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(sdf_tmp_43)};
match sdf_tmp_44 {::std::result::Result::Ok(v284) => {{let sdf_tmp_45: SdfBytes = ::std::clone::Clone::clone(&(v284)); sdf_tmp_45}},
::std::result::Result::Err(v285) => {return {let sdf_tmp_46: ::std::string::String = ::std::clone::Clone::clone(&(v285));
::std::result::Result::Err(sdf_tmp_46)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_42.concat(&sdf_tmp_47)};
let sdf_tmp_51: SdfBytes = {let sdf_tmp_49: u8 = 46u8;
let sdf_tmp_50: u8 = 46u8;
SdfBytes::new(vec![sdf_tmp_49,sdf_tmp_50])};
sdf_tmp_48.concat(&sdf_tmp_51)};
let sdf_tmp_57: SdfBytes = {let sdf_tmp_54: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_53: u64 = ::std::clone::Clone::clone(&(v279.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_73.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location3_end));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(sdf_tmp_53)};
match sdf_tmp_54 {::std::result::Result::Ok(v286) => {{let sdf_tmp_55: SdfBytes = ::std::clone::Clone::clone(&(v286)); sdf_tmp_55}},
::std::result::Result::Err(v287) => {return {let sdf_tmp_56: ::std::string::String = ::std::clone::Clone::clone(&(v287));
::std::result::Result::Err(sdf_tmp_56)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_52.concat(&sdf_tmp_57)}; sdf_tmp_58}},
}};
sdf_tmp_16.concat(&sdf_tmp_59)};
let sdf_tmp_71: SdfBytes = {let sdf_tmp_61: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location> = ::std::clone::Clone::clone(&(v279.MP3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_74));
match sdf_tmp_61 {::std::option::Option::Some(v293) => {{let sdf_tmp_69: SdfBytes = {let sdf_tmp_67: SdfBytes = {let sdf_tmp_62: u8 = 10u8;
let sdf_tmp_63: u8 = 32u8;
let sdf_tmp_64: u8 = 32u8;
let sdf_tmp_65: u8 = 124u8;
let sdf_tmp_66: u8 = 32u8;
SdfBytes::new(vec![sdf_tmp_62,sdf_tmp_63,sdf_tmp_64,sdf_tmp_65,sdf_tmp_66])};
let sdf_tmp_68: SdfBytes = ::std::clone::Clone::clone(&(v293.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_bytes));
sdf_tmp_67.concat(&sdf_tmp_68)}; sdf_tmp_69}},
::std::option::Option::None => {{let sdf_tmp_70: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_70}},
}};
sdf_tmp_60.concat(&sdf_tmp_71)};
::std::result::Result::Ok(sdf_tmp_72)}; sdf_tmp_73}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235(v295: SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic,v296: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235_sdf_shared(&v295,&v296)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235_sdf_shared(v295: &SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic,v296: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_198: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_197: SdfBytes = {let sdf_tmp_116: SdfBytes = {let sdf_tmp_83: SdfBytes = {let sdf_tmp_44: SdfBytes = {let sdf_tmp_32: SdfBytes = {let sdf_tmp_25: SdfBytes = {let sdf_tmp_21: SdfBytes = {let sdf_tmp_5: SdfBytes = {let sdf_tmp_2: ::std::result::Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_0: ::std::string::String = ::std::clone::Clone::clone(&(v295.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic8_severity));
let sdf_tmp_1: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(sdf_tmp_0,sdf_tmp_1)};
match sdf_tmp_2 {::std::result::Result::Ok(v297) => {{let sdf_tmp_3: SdfBytes = ::std::clone::Clone::clone(&(v297)); sdf_tmp_3}},
::std::result::Result::Err(v298) => {return {let sdf_tmp_4: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_4)};(); unreachable!("SDF noncompletion")},
}};
let sdf_tmp_20: SdfBytes = {let sdf_tmp_6: ::std::option::Option<::std::string::String> = ::std::clone::Clone::clone(&(v295.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic4_code));
match sdf_tmp_6 {::std::option::Option::Some(v299) => {{let sdf_tmp_18: SdfBytes = {let sdf_tmp_15: SdfBytes = {let sdf_tmp_8: SdfBytes = {let sdf_tmp_7: u8 = 91u8;
SdfBytes::new(vec![sdf_tmp_7])};
let sdf_tmp_14: SdfBytes = {let sdf_tmp_11: ::std::result::Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_9: ::std::string::String = ::std::clone::Clone::clone(&(v299));
let sdf_tmp_10: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(sdf_tmp_9,sdf_tmp_10)};
match sdf_tmp_11 {::std::result::Result::Ok(v300) => {{let sdf_tmp_12: SdfBytes = ::std::clone::Clone::clone(&(v300)); sdf_tmp_12}},
::std::result::Result::Err(v301) => {return {let sdf_tmp_13: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_13)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_8.concat(&sdf_tmp_14)};
let sdf_tmp_17: SdfBytes = {let sdf_tmp_16: u8 = 93u8;
SdfBytes::new(vec![sdf_tmp_16])};
sdf_tmp_15.concat(&sdf_tmp_17)}; sdf_tmp_18}},
::std::option::Option::None => {{let sdf_tmp_19: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_19}},
}};
sdf_tmp_5.concat(&sdf_tmp_20)};
let sdf_tmp_24: SdfBytes = {let sdf_tmp_22: u8 = 58u8;
let sdf_tmp_23: u8 = 32u8;
SdfBytes::new(vec![sdf_tmp_22,sdf_tmp_23])};
sdf_tmp_21.concat(&sdf_tmp_24)};
let sdf_tmp_31: SdfBytes = {let sdf_tmp_28: ::std::result::Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_26: ::std::string::String = ::std::clone::Clone::clone(&(v295.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_message.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback));
let sdf_tmp_27: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(sdf_tmp_26,sdf_tmp_27)};
match sdf_tmp_28 {::std::result::Result::Ok(v302) => {{let sdf_tmp_29: SdfBytes = ::std::clone::Clone::clone(&(v302)); sdf_tmp_29}},
::std::result::Result::Err(v303) => {return {let sdf_tmp_30: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_30)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_25.concat(&sdf_tmp_31)};
let sdf_tmp_43: SdfBytes = {let sdf_tmp_33: ::std::option::Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location> = ::std::clone::Clone::clone(&(v295.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_primary));
match sdf_tmp_33 {::std::option::Option::Some(v304) => {{let sdf_tmp_41: SdfBytes = {let sdf_tmp_35: SdfBytes = {let sdf_tmp_34: u8 = 10u8;
SdfBytes::new(vec![sdf_tmp_34])};
let sdf_tmp_40: SdfBytes = {let sdf_tmp_37: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_36: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = ::std::clone::Clone::clone(&(v304));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217_sdf_shared(&sdf_tmp_36,v296)};
match sdf_tmp_37 {::std::result::Result::Ok(v305) => {{let sdf_tmp_38: SdfBytes = ::std::clone::Clone::clone(&(v305)); sdf_tmp_38}},
::std::result::Result::Err(v306) => {return {let sdf_tmp_39: ::std::string::String = ::std::clone::Clone::clone(&(v306));
::std::result::Result::Err(sdf_tmp_39)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_35.concat(&sdf_tmp_40)}; sdf_tmp_41}},
::std::option::Option::None => {{let sdf_tmp_42: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_42}},
}};
sdf_tmp_32.concat(&sdf_tmp_43)};
let sdf_tmp_82: SdfBytes = {let mut v307: SdfBytes = {SdfBytes::new(vec![])};let mut v310: bool = true;{let sdf_tmp_45: ::std::vec::Vec<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label> = ::std::clone::Clone::clone(&(v295.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic6_labels));
let mut sdf_tmp_77 = sdf_tmp_45.into_iter(); 'sdf_loop_309: loop {let v308 = match sdf_tmp_77.next() {Some(sdf_tmp_78)=>sdf_tmp_78,None=>break 'sdf_loop_309};{v307 = {let sdf_tmp_51: SdfBytes = {let sdf_tmp_46: SdfBytes = ::std::clone::Clone::clone(&(v307));
let sdf_tmp_50: SdfBytes = {let sdf_tmp_47: bool = ::std::clone::Clone::clone(&(v310));
if sdf_tmp_47 {{let sdf_tmp_48: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_48}} else {{let sdf_tmp_49: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_49}}};
sdf_tmp_46.concat(&sdf_tmp_50)};
let sdf_tmp_76: SdfBytes = {let sdf_tmp_59: SdfBytes = {let sdf_tmp_53: SdfBytes = {let sdf_tmp_52: u8 = 10u8;
SdfBytes::new(vec![sdf_tmp_52])};
let sdf_tmp_58: SdfBytes = {let sdf_tmp_55: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_54: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = ::std::clone::Clone::clone(&(v308.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label8_location));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217_sdf_shared(&sdf_tmp_54,v296)};
match sdf_tmp_55 {::std::result::Result::Ok(v311) => {{let sdf_tmp_56: SdfBytes = ::std::clone::Clone::clone(&(v311)); sdf_tmp_56}},
::std::result::Result::Err(v312) => {return {let sdf_tmp_57: ::std::string::String = ::std::clone::Clone::clone(&(v312));
::std::result::Result::Err(sdf_tmp_57)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_53.concat(&sdf_tmp_58)};
let sdf_tmp_75: SdfBytes = {let sdf_tmp_60: ::std::option::Option<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message> = ::std::clone::Clone::clone(&(v308.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label7_message));
match sdf_tmp_60 {::std::option::Option::Some(v313) => {{let sdf_tmp_73: SdfBytes = {let sdf_tmp_66: SdfBytes = {let sdf_tmp_61: u8 = 10u8;
let sdf_tmp_62: u8 = 32u8;
let sdf_tmp_63: u8 = 32u8;
let sdf_tmp_64: u8 = 61u8;
let sdf_tmp_65: u8 = 32u8;
SdfBytes::new(vec![sdf_tmp_61,sdf_tmp_62,sdf_tmp_63,sdf_tmp_64,sdf_tmp_65])};
let sdf_tmp_72: SdfBytes = {let sdf_tmp_69: ::std::result::Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_67: ::std::string::String = ::std::clone::Clone::clone(&(v313.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback));
let sdf_tmp_68: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(sdf_tmp_67,sdf_tmp_68)};
match sdf_tmp_69 {::std::result::Result::Ok(v314) => {{let sdf_tmp_70: SdfBytes = ::std::clone::Clone::clone(&(v314)); sdf_tmp_70}},
::std::result::Result::Err(v315) => {return {let sdf_tmp_71: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_71)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_66.concat(&sdf_tmp_72)}; sdf_tmp_73}},
::std::option::Option::None => {{let sdf_tmp_74: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_74}},
}};
sdf_tmp_59.concat(&sdf_tmp_75)};
sdf_tmp_51.concat(&sdf_tmp_76)};v310 = false;()};};};{let sdf_tmp_81: SdfBytes = {let sdf_tmp_79: SdfBytes = ::std::clone::Clone::clone(&(v307));
let sdf_tmp_80: SdfBytes = {SdfBytes::new(vec![])};
sdf_tmp_79.concat(&sdf_tmp_80)}; sdf_tmp_81}};
sdf_tmp_44.concat(&sdf_tmp_82)};
let sdf_tmp_115: SdfBytes = {let mut v316: SdfBytes = {SdfBytes::new(vec![])};let mut v319: bool = true;{let sdf_tmp_84: ::std::vec::Vec<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message> = ::std::clone::Clone::clone(&(v295.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_notes));
let mut sdf_tmp_110 = sdf_tmp_84.into_iter(); 'sdf_loop_318: loop {let v317 = match sdf_tmp_110.next() {Some(sdf_tmp_111)=>sdf_tmp_111,None=>break 'sdf_loop_318};{v316 = {let sdf_tmp_90: SdfBytes = {let sdf_tmp_85: SdfBytes = ::std::clone::Clone::clone(&(v316));
let sdf_tmp_89: SdfBytes = {let sdf_tmp_86: bool = ::std::clone::Clone::clone(&(v319));
if sdf_tmp_86 {{let sdf_tmp_87: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_87}} else {{let sdf_tmp_88: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_88}}};
sdf_tmp_85.concat(&sdf_tmp_89)};
let sdf_tmp_109: SdfBytes = {let sdf_tmp_102: SdfBytes = {let sdf_tmp_91: u8 = 10u8;
let sdf_tmp_92: u8 = 32u8;
let sdf_tmp_93: u8 = 32u8;
let sdf_tmp_94: u8 = 61u8;
let sdf_tmp_95: u8 = 32u8;
let sdf_tmp_96: u8 = 110u8;
let sdf_tmp_97: u8 = 111u8;
let sdf_tmp_98: u8 = 116u8;
let sdf_tmp_99: u8 = 101u8;
let sdf_tmp_100: u8 = 58u8;
let sdf_tmp_101: u8 = 32u8;
SdfBytes::new(vec![sdf_tmp_91,sdf_tmp_92,sdf_tmp_93,sdf_tmp_94,sdf_tmp_95,sdf_tmp_96,sdf_tmp_97,sdf_tmp_98,sdf_tmp_99,sdf_tmp_100,sdf_tmp_101])};
let sdf_tmp_108: SdfBytes = {let sdf_tmp_105: ::std::result::Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_103: ::std::string::String = ::std::clone::Clone::clone(&(v317.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback));
let sdf_tmp_104: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(sdf_tmp_103,sdf_tmp_104)};
match sdf_tmp_105 {::std::result::Result::Ok(v320) => {{let sdf_tmp_106: SdfBytes = ::std::clone::Clone::clone(&(v320)); sdf_tmp_106}},
::std::result::Result::Err(v321) => {return {let sdf_tmp_107: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_107)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_102.concat(&sdf_tmp_108)};
sdf_tmp_90.concat(&sdf_tmp_109)};v319 = false;()};};};{let sdf_tmp_114: SdfBytes = {let sdf_tmp_112: SdfBytes = ::std::clone::Clone::clone(&(v316));
let sdf_tmp_113: SdfBytes = {SdfBytes::new(vec![])};
sdf_tmp_112.concat(&sdf_tmp_113)}; sdf_tmp_114}};
sdf_tmp_83.concat(&sdf_tmp_115)};
let sdf_tmp_196: SdfBytes = {let mut v322: SdfBytes = {SdfBytes::new(vec![])};let mut v325: bool = true;{let sdf_tmp_117: ::std::vec::Vec<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix> = ::std::clone::Clone::clone(&(v295.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_fixes));
let mut sdf_tmp_191 = sdf_tmp_117.into_iter(); 'sdf_loop_324: loop {let v323 = match sdf_tmp_191.next() {Some(sdf_tmp_192)=>sdf_tmp_192,None=>break 'sdf_loop_324};{v322 = {let sdf_tmp_123: SdfBytes = {let sdf_tmp_118: SdfBytes = ::std::clone::Clone::clone(&(v322));
let sdf_tmp_122: SdfBytes = {let sdf_tmp_119: bool = ::std::clone::Clone::clone(&(v325));
if sdf_tmp_119 {{let sdf_tmp_120: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_120}} else {{let sdf_tmp_121: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_121}}};
sdf_tmp_118.concat(&sdf_tmp_122)};
let sdf_tmp_190: SdfBytes = {let sdf_tmp_142: SdfBytes = {let sdf_tmp_135: SdfBytes = {let sdf_tmp_124: u8 = 10u8;
let sdf_tmp_125: u8 = 32u8;
let sdf_tmp_126: u8 = 32u8;
let sdf_tmp_127: u8 = 61u8;
let sdf_tmp_128: u8 = 32u8;
let sdf_tmp_129: u8 = 104u8;
let sdf_tmp_130: u8 = 101u8;
let sdf_tmp_131: u8 = 108u8;
let sdf_tmp_132: u8 = 112u8;
let sdf_tmp_133: u8 = 58u8;
let sdf_tmp_134: u8 = 32u8;
SdfBytes::new(vec![sdf_tmp_124,sdf_tmp_125,sdf_tmp_126,sdf_tmp_127,sdf_tmp_128,sdf_tmp_129,sdf_tmp_130,sdf_tmp_131,sdf_tmp_132,sdf_tmp_133,sdf_tmp_134])};
let sdf_tmp_141: SdfBytes = {let sdf_tmp_138: ::std::result::Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_136: ::std::string::String = ::std::clone::Clone::clone(&(v323.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix7_message.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback));
let sdf_tmp_137: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(sdf_tmp_136,sdf_tmp_137)};
match sdf_tmp_138 {::std::result::Result::Ok(v326) => {{let sdf_tmp_139: SdfBytes = ::std::clone::Clone::clone(&(v326)); sdf_tmp_139}},
::std::result::Result::Err(v327) => {return {let sdf_tmp_140: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_140)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_135.concat(&sdf_tmp_141)};
let sdf_tmp_189: SdfBytes = {let mut v328: SdfBytes = {SdfBytes::new(vec![])};let mut v331: bool = true;{let sdf_tmp_143: ::std::vec::Vec<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit> = ::std::clone::Clone::clone(&(v323.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix5_edits));
let mut sdf_tmp_184 = sdf_tmp_143.into_iter(); 'sdf_loop_330: loop {let v329 = match sdf_tmp_184.next() {Some(sdf_tmp_185)=>sdf_tmp_185,None=>break 'sdf_loop_330};{v328 = {let sdf_tmp_149: SdfBytes = {let sdf_tmp_144: SdfBytes = ::std::clone::Clone::clone(&(v328));
let sdf_tmp_148: SdfBytes = {let sdf_tmp_145: bool = ::std::clone::Clone::clone(&(v331));
if sdf_tmp_145 {{let sdf_tmp_146: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_146}} else {{let sdf_tmp_147: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_147}}};
sdf_tmp_144.concat(&sdf_tmp_148)};
let sdf_tmp_183: SdfBytes = {let sdf_tmp_177: SdfBytes = {let sdf_tmp_157: SdfBytes = {let sdf_tmp_151: SdfBytes = {let sdf_tmp_150: u8 = 10u8;
SdfBytes::new(vec![sdf_tmp_150])};
let sdf_tmp_156: SdfBytes = {let sdf_tmp_153: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_152: provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location = ::std::clone::Clone::clone(&(v329.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit8_location));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217_sdf_shared(&sdf_tmp_152,v296)};
match sdf_tmp_153 {::std::result::Result::Ok(v332) => {{let sdf_tmp_154: SdfBytes = ::std::clone::Clone::clone(&(v332)); sdf_tmp_154}},
::std::result::Result::Err(v333) => {return {let sdf_tmp_155: ::std::string::String = ::std::clone::Clone::clone(&(v333));
::std::result::Result::Err(sdf_tmp_155)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_151.concat(&sdf_tmp_156)};
let sdf_tmp_176: SdfBytes = {let sdf_tmp_158: u8 = 10u8;
let sdf_tmp_159: u8 = 32u8;
let sdf_tmp_160: u8 = 32u8;
let sdf_tmp_161: u8 = 61u8;
let sdf_tmp_162: u8 = 32u8;
let sdf_tmp_163: u8 = 114u8;
let sdf_tmp_164: u8 = 101u8;
let sdf_tmp_165: u8 = 112u8;
let sdf_tmp_166: u8 = 108u8;
let sdf_tmp_167: u8 = 97u8;
let sdf_tmp_168: u8 = 99u8;
let sdf_tmp_169: u8 = 101u8;
let sdf_tmp_170: u8 = 109u8;
let sdf_tmp_171: u8 = 101u8;
let sdf_tmp_172: u8 = 110u8;
let sdf_tmp_173: u8 = 116u8;
let sdf_tmp_174: u8 = 58u8;
let sdf_tmp_175: u8 = 32u8;
SdfBytes::new(vec![sdf_tmp_158,sdf_tmp_159,sdf_tmp_160,sdf_tmp_161,sdf_tmp_162,sdf_tmp_163,sdf_tmp_164,sdf_tmp_165,sdf_tmp_166,sdf_tmp_167,sdf_tmp_168,sdf_tmp_169,sdf_tmp_170,sdf_tmp_171,sdf_tmp_172,sdf_tmp_173,sdf_tmp_174,sdf_tmp_175])};
sdf_tmp_157.concat(&sdf_tmp_176)};
let sdf_tmp_182: SdfBytes = {let sdf_tmp_179: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_178: ::std::string::String = ::std::clone::Clone::clone(&(v329.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit11_replacement));
SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(sdf_tmp_178)};
match sdf_tmp_179 {::std::result::Result::Ok(v334) => {{let sdf_tmp_180: SdfBytes = ::std::clone::Clone::clone(&(v334)); sdf_tmp_180}},
::std::result::Result::Err(v335) => {return {let sdf_tmp_181: ::std::string::String = ::std::clone::Clone::clone(&(v335));
::std::result::Result::Err(sdf_tmp_181)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_177.concat(&sdf_tmp_182)};
sdf_tmp_149.concat(&sdf_tmp_183)};v331 = false;()};};};{let sdf_tmp_188: SdfBytes = {let sdf_tmp_186: SdfBytes = ::std::clone::Clone::clone(&(v328));
let sdf_tmp_187: SdfBytes = {SdfBytes::new(vec![])};
sdf_tmp_186.concat(&sdf_tmp_187)}; sdf_tmp_188}};
sdf_tmp_142.concat(&sdf_tmp_189)};
sdf_tmp_123.concat(&sdf_tmp_190)};v325 = false;()};};};{let sdf_tmp_195: SdfBytes = {let sdf_tmp_193: SdfBytes = ::std::clone::Clone::clone(&(v322));
let sdf_tmp_194: SdfBytes = {SdfBytes::new(vec![])};
sdf_tmp_193.concat(&sdf_tmp_194)}; sdf_tmp_195}};
sdf_tmp_116.concat(&sdf_tmp_196)};
::std::result::Result::Ok(sdf_tmp_197)}; sdf_tmp_198}}}}

pub(crate) fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277(v337: SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v338: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<SdfBytes,::std::string::String>{SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277_sdf_shared(&v337,&v338)}


 fn SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277_sdf_shared(v337: &SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v338: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<SdfBytes,::std::string::String> {{{{let sdf_tmp_19: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_18: SdfBytes = {let mut v339: SdfBytes = {SdfBytes::new(vec![])};let mut v342: bool = true;{let sdf_tmp_0: ::std::vec::Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic> = ::std::clone::Clone::clone(&(v337.MM2_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet11_diagnostics));
let mut sdf_tmp_13 = sdf_tmp_0.into_iter(); 'sdf_loop_341: loop {let v340 = match sdf_tmp_13.next() {Some(sdf_tmp_14)=>sdf_tmp_14,None=>break 'sdf_loop_341};{v339 = {let sdf_tmp_7: SdfBytes = {let sdf_tmp_1: SdfBytes = ::std::clone::Clone::clone(&(v339));
let sdf_tmp_6: SdfBytes = {let sdf_tmp_2: bool = ::std::clone::Clone::clone(&(v342));
if sdf_tmp_2 {{let sdf_tmp_3: SdfBytes = {SdfBytes::new(vec![])}; sdf_tmp_3}} else {{let sdf_tmp_5: SdfBytes = {let sdf_tmp_4: u8 = 10u8;
SdfBytes::new(vec![sdf_tmp_4])}; sdf_tmp_5}}};
sdf_tmp_1.concat(&sdf_tmp_6)};
let sdf_tmp_12: SdfBytes = {let sdf_tmp_9: ::std::result::Result<SdfBytes,::std::string::String> = {let sdf_tmp_8: SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic = ::std::clone::Clone::clone(&(v340));
SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235_sdf_shared(&sdf_tmp_8,v338)};
match sdf_tmp_9 {::std::result::Result::Ok(v343) => {{let sdf_tmp_10: SdfBytes = ::std::clone::Clone::clone(&(v343)); sdf_tmp_10}},
::std::result::Result::Err(v344) => {return {let sdf_tmp_11: ::std::string::String = ::std::clone::Clone::clone(&(v344));
::std::result::Result::Err(sdf_tmp_11)};(); unreachable!("SDF noncompletion")},
}};
sdf_tmp_7.concat(&sdf_tmp_12)};v342 = false;()};};};{let sdf_tmp_17: SdfBytes = {let sdf_tmp_15: SdfBytes = ::std::clone::Clone::clone(&(v339));
let sdf_tmp_16: SdfBytes = {SdfBytes::new(vec![])};
sdf_tmp_15.concat(&sdf_tmp_16)}; sdf_tmp_17}};
::std::result::Result::Ok(sdf_tmp_18)}; sdf_tmp_19}}}}

pub fn SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman(v346: SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v347: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<::std::string::String,::std::string::String>{SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman_sdf_shared(&v346,&v347)}


 fn SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman_sdf_shared(v346: &SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v347: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<::std::string::String,::std::string::String> {{{{let sdf_tmp_9: ::std::result::Result<::std::string::String,::std::string::String> = {let sdf_tmp_8: ::std::string::String = {let sdf_tmp_5: ::std::result::Result<::std::string::String,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_3: SdfBytes = {let sdf_tmp_0: ::std::result::Result<SdfBytes,::std::string::String> = {SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277_sdf_shared(v346,v347)};
match sdf_tmp_0 {::std::result::Result::Ok(v348) => {{let sdf_tmp_1: SdfBytes = ::std::clone::Clone::clone(&(v348)); sdf_tmp_1}},
::std::result::Result::Err(v349) => {return {let sdf_tmp_2: ::std::string::String = ::std::clone::Clone::clone(&(v349));
::std::result::Result::Err(sdf_tmp_2)};(); unreachable!("SDF noncompletion")},
}};
let sdf_tmp_4: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(sdf_tmp_3,sdf_tmp_4)};
match sdf_tmp_5 {::std::result::Result::Ok(v350) => {{let sdf_tmp_6: ::std::string::String = ::std::clone::Clone::clone(&(v350)); sdf_tmp_6}},
::std::result::Result::Err(v351) => {return {let sdf_tmp_7: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_7)};(); unreachable!("SDF noncompletion")},
}};
::std::result::Result::Ok(sdf_tmp_8)}; sdf_tmp_9}}}}

pub fn SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson(v353: SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v354: ::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>)->::std::result::Result<::std::string::String,::std::string::String>{SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson_sdf_shared(&v353,&v354)}


 fn SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson_sdf_shared(v353: &SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,v354: &::std::vec::Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>) -> ::std::result::Result<::std::string::String,::std::string::String> {{{{let sdf_tmp_9: ::std::result::Result<::std::string::String,::std::string::String> = {let sdf_tmp_8: ::std::string::String = {let sdf_tmp_5: ::std::result::Result<::std::string::String,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> = {let sdf_tmp_3: SdfBytes = {let sdf_tmp_0: ::std::result::Result<SdfBytes,::std::string::String> = {SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212_sdf_shared(v353,v354)};
match sdf_tmp_0 {::std::result::Result::Ok(v355) => {{let sdf_tmp_1: SdfBytes = ::std::clone::Clone::clone(&(v355)); sdf_tmp_1}},
::std::result::Result::Err(v356) => {return {let sdf_tmp_2: ::std::string::String = ::std::clone::Clone::clone(&(v356));
::std::result::Result::Err(sdf_tmp_2)};(); unreachable!("SDF noncompletion")},
}};
let sdf_tmp_4: u64 = 18446744073709551615u64;
SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(sdf_tmp_3,sdf_tmp_4)};
match sdf_tmp_5 {::std::result::Result::Ok(v357) => {{let sdf_tmp_6: ::std::string::String = ::std::clone::Clone::clone(&(v357)); sdf_tmp_6}},
::std::result::Result::Err(v358) => {return {let sdf_tmp_7: ::std::string::String = ::std::string::String::from("invalid-text");
::std::result::Result::Err(sdf_tmp_7)};(); unreachable!("SDF noncompletion")},
}};
::std::result::Result::Ok(sdf_tmp_8)}; sdf_tmp_9}}}}

pub fn SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(v360: ::std::string::String) -> () {{{println!("{}", {let sdf_tmp_0: ::std::string::String = ::std::clone::Clone::clone(&(v360)); sdf_tmp_0});()}}}
#[allow(non_snake_case)]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct MessageArg{pub name:String,pub value:String,}
#[allow(non_snake_case)]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Message{pub fallback:String,pub key:Option<String>,pub arguments:Vec<MessageArg>,}
#[allow(non_snake_case)]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Label{pub location:provenance::Location,pub message:Option<Message>,}
#[allow(non_snake_case)]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct TextEdit{pub location:provenance::Location,pub replacement:String,}
#[allow(non_snake_case)]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SuggestedFix{pub message:Message,pub edits:Vec<TextEdit>,}
#[allow(non_snake_case)]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Diagnostic{pub severity:String,pub code:Option<String>,pub message:Message,pub primary:Option<provenance::Location>,pub labels:Vec<Label>,pub notes:Vec<Message>,pub fixes:Vec<SuggestedFix>,}
#[allow(non_snake_case)]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct DiagnosticSet{pub diagnostics:Vec<Diagnostic>,}
#[allow(non_snake_case)]
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SourceSnapshot{pub source:String,pub input:Vec<u8>,}

#[allow(non_snake_case,dead_code)] mod sdf_projection{use super::*;
pub(super) fn to0(v:&(),d:u64)->Result<(),()>{if d>128{return Err(())}Ok(())}
pub(super) fn from0(v:&(),d:u64)->Result<(),()>{if d>128{return Err(())}Ok(())}
pub(super) fn own0(v:(),d:u64)->Result<(),()>{if d>128{return Err(())}Ok(v)}
pub(super) fn take0(v:(),d:u64)->Result<(),()>{if d>128{return Err(())}Ok(v)}
pub(super) fn to1(v:&String,d:u64)->Result<String,()>{if d>128{return Err(())}Ok(v.clone())}
pub(super) fn from1(v:&String,d:u64)->Result<String,()>{if d>128{return Err(())}Ok(v.clone())}
pub(super) fn own1(v:String,d:u64)->Result<String,()>{if d>128{return Err(())}Ok(v)}
pub(super) fn take1(v:String,d:u64)->Result<String,()>{if d>128{return Err(())}Ok(v)}
pub(super) fn to2(v:&u64,d:u64)->Result<u64,()>{if d>128{return Err(())}Ok(*v)}
pub(super) fn from2(v:&u64,d:u64)->Result<u64,()>{if d>128{return Err(())}Ok(*v)}
pub(super) fn own2(v:u64,d:u64)->Result<u64,()>{if d>128{return Err(())}Ok(v)}
pub(super) fn take2(v:u64,d:u64)->Result<u64,()>{if d>128{return Err(())}Ok(v)}
pub(super) fn to3(v:&Option<String>,d:u64)->Result<Option<String>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(to1(x,d)?)})}
pub(super) fn from3(v:&Option<String>,d:u64)->Result<Option<String>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(from1(x,d)?)})}
pub(super) fn own3(v:Option<String>,d:u64)->Result<Option<String>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(own1(x,d)?)})}
pub(super) fn take3(v:Option<String>,d:u64)->Result<Option<String>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(take1(x,d)?)})}
pub(super) fn to4(v:&Option<Message>,d:u64)->Result<Option<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(to16(x,d)?)})}
pub(super) fn from4(v:&Option<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,d:u64)->Result<Option<Message>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(from16(x,d)?)})}
pub(super) fn own4(v:Option<Message>,d:u64)->Result<Option<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(own16(x,d)?)})}
pub(super) fn take4(v:Option<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,d:u64)->Result<Option<Message>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(take16(x,d)?)})}
pub(super) fn to5(v:&Option<provenance::TextRange>,d:u64)->Result<Option<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(to24(x,d)?)})}
pub(super) fn from5(v:&Option<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange>,d:u64)->Result<Option<provenance::TextRange>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(from24(x,d)?)})}
pub(super) fn own5(v:Option<provenance::TextRange>,d:u64)->Result<Option<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(own24(x,d)?)})}
pub(super) fn take5(v:Option<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange>,d:u64)->Result<Option<provenance::TextRange>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(take24(x,d)?)})}
pub(super) fn to6(v:&Option<provenance::Location>,d:u64)->Result<Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(to25(x,d)?)})}
pub(super) fn from6(v:&Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>,d:u64)->Result<Option<provenance::Location>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(from25(x,d)?)})}
pub(super) fn own6(v:Option<provenance::Location>,d:u64)->Result<Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(own25(x,d)?)})}
pub(super) fn take6(v:Option<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location>,d:u64)->Result<Option<provenance::Location>,()>{if d>128{return Err(())}Ok(match v{None=>None,Some(x)=>Some(take25(x,d)?)})}
pub(super) fn to7(v:&[MessageArg],d:u64)->Result<Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|to15(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn from7(v:&Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg>,d:u64)->Result<Vec<MessageArg>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|from15(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn own7(v:Vec<MessageArg>,d:u64)->Result<Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|own15(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn take7(v:Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg>,d:u64)->Result<Vec<MessageArg>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|take15(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn to8(v:&[Message],d:u64)->Result<Vec<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|to16(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn from8(v:&Vec<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,d:u64)->Result<Vec<Message>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|from16(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn own8(v:Vec<Message>,d:u64)->Result<Vec<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|own16(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn take8(v:Vec<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message>,d:u64)->Result<Vec<Message>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|take16(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn to9(v:&[Label],d:u64)->Result<Vec<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|to17(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn from9(v:&Vec<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label>,d:u64)->Result<Vec<Label>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|from17(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn own9(v:Vec<Label>,d:u64)->Result<Vec<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|own17(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn take9(v:Vec<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label>,d:u64)->Result<Vec<Label>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|take17(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn to10(v:&[TextEdit],d:u64)->Result<Vec<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|to18(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn from10(v:&Vec<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit>,d:u64)->Result<Vec<TextEdit>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|from18(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn own10(v:Vec<TextEdit>,d:u64)->Result<Vec<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|own18(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn take10(v:Vec<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit>,d:u64)->Result<Vec<TextEdit>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|take18(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn to11(v:&[SuggestedFix],d:u64)->Result<Vec<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|to19(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn from11(v:&Vec<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix>,d:u64)->Result<Vec<SuggestedFix>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|from19(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn own11(v:Vec<SuggestedFix>,d:u64)->Result<Vec<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|own19(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn take11(v:Vec<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix>,d:u64)->Result<Vec<SuggestedFix>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|take19(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn to12(v:&[Diagnostic],d:u64)->Result<Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|to20(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn from12(v:&Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic>,d:u64)->Result<Vec<Diagnostic>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|from20(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn own12(v:Vec<Diagnostic>,d:u64)->Result<Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|own20(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn take12(v:Vec<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic>,d:u64)->Result<Vec<Diagnostic>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|take20(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn to13(v:&[SourceSnapshot],d:u64)->Result<Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|to22(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn from13(v:&Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>,d:u64)->Result<Vec<SourceSnapshot>,()>{if d>128{return Err(())}Ok(v.iter().map(|x|from22(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn own13(v:Vec<SourceSnapshot>,d:u64)->Result<Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|own22(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn take13(v:Vec<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot>,d:u64)->Result<Vec<SourceSnapshot>,()>{if d>128{return Err(())}Ok(v.into_iter().map(|x|take22(x,d)).collect::<Result<Vec<_>,()>>()?)}
pub(super) fn to14(v:&Result<String,String>,d:u64)->Result<Result<String,String>,()>{if d>128{return Err(())}Ok(match v{Ok(x)=>Ok(to1(x,d)?),Err(x)=>Err(to1(x,d)?)})}
pub(super) fn from14(v:&Result<String,String>,d:u64)->Result<Result<String,String>,()>{if d>128{return Err(())}Ok(match v{Ok(x)=>Ok(from1(x,d)?),Err(x)=>Err(from1(x,d)?)})}
pub(super) fn own14(v:Result<String,String>,d:u64)->Result<Result<String,String>,()>{if d>128{return Err(())}Ok(match v{Ok(x)=>Ok(own1(x,d)?),Err(x)=>Err(own1(x,d)?)})}
pub(super) fn take14(v:Result<String,String>,d:u64)->Result<Result<String,String>,()>{if d>128{return Err(())}Ok(match v{Ok(x)=>Ok(take1(x,d)?),Err(x)=>Err(take1(x,d)?)})}
pub(super) fn to15(v:&MessageArg,d:u64)->Result<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg,()>{if d>128{return Err(())}Ok(SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg{MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg4_name:to1(&v.name,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg5_value:to1(&v.value,d)?,})}
pub(super) fn from15(v:&SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg,d:u64)->Result<MessageArg,()>{if d>128{return Err(())}Ok(MessageArg{name:from1(&v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg4_name,d)?,value:from1(&v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg5_value,d)?,})}
pub(super) fn own15(v:MessageArg,d:u64)->Result<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg,()>{if d>128{return Err(())}Ok(SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg{MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg4_name:own1(v.name,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg5_value:own1(v.value,d)?,})}
pub(super) fn take15(v:SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg,d:u64)->Result<MessageArg,()>{if d>128{return Err(())}Ok(MessageArg{name:take1(v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg4_name,d)?,value:take1(v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg5_value,d)?,})}
pub(super) fn to16(v:&Message,d:u64)->Result<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,()>{if d>128{return Err(())}Ok(SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message{MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback:to1(&v.fallback,d)?,MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message3_key:to3(&v.key,d)?,MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message9_arguments:to7(&v.arguments,d)?,})}
pub(super) fn from16(v:&SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,d:u64)->Result<Message,()>{if d>128{return Err(())}Ok(Message{fallback:from1(&v.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback,d)?,key:from3(&v.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message3_key,d)?,arguments:from7(&v.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message9_arguments,d)?,})}
pub(super) fn own16(v:Message,d:u64)->Result<SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,()>{if d>128{return Err(())}Ok(SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message{MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback:own1(v.fallback,d)?,MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message3_key:own3(v.key,d)?,MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message9_arguments:own7(v.arguments,d)?,})}
pub(super) fn take16(v:SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message,d:u64)->Result<Message,()>{if d>128{return Err(())}Ok(Message{fallback:take1(v.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message8_fallback,d)?,key:take3(v.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message3_key,d)?,arguments:take7(v.MM2_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message9_arguments,d)?,})}
pub(super) fn to17(v:&Label,d:u64)->Result<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label,()>{if d>128{return Err(())}Ok(SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label{MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label8_location:to25(&v.location,d)?,MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label7_message:to4(&v.message,d)?,})}
pub(super) fn from17(v:&SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label,d:u64)->Result<Label,()>{if d>128{return Err(())}Ok(Label{location:from25(&v.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label8_location,d)?,message:from4(&v.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label7_message,d)?,})}
pub(super) fn own17(v:Label,d:u64)->Result<SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label,()>{if d>128{return Err(())}Ok(SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label{MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label8_location:own25(v.location,d)?,MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label7_message:own4(v.message,d)?,})}
pub(super) fn take17(v:SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label,d:u64)->Result<Label,()>{if d>128{return Err(())}Ok(Label{location:take25(v.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label8_location,d)?,message:take4(v.MM2_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label7_message,d)?,})}
pub(super) fn to18(v:&TextEdit,d:u64)->Result<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit,()>{if d>128{return Err(())}Ok(SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit{MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit8_location:to25(&v.location,d)?,MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit11_replacement:to1(&v.replacement,d)?,})}
pub(super) fn from18(v:&SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit,d:u64)->Result<TextEdit,()>{if d>128{return Err(())}Ok(TextEdit{location:from25(&v.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit8_location,d)?,replacement:from1(&v.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit11_replacement,d)?,})}
pub(super) fn own18(v:TextEdit,d:u64)->Result<SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit,()>{if d>128{return Err(())}Ok(SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit{MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit8_location:own25(v.location,d)?,MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit11_replacement:own1(v.replacement,d)?,})}
pub(super) fn take18(v:SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit,d:u64)->Result<TextEdit,()>{if d>128{return Err(())}Ok(TextEdit{location:take25(v.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit8_location,d)?,replacement:take1(v.MM2_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit11_replacement,d)?,})}
pub(super) fn to19(v:&SuggestedFix,d:u64)->Result<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix,()>{if d>128{return Err(())}Ok(SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix{MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix7_message:to16(&v.message,d)?,MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix5_edits:to10(&v.edits,d)?,})}
pub(super) fn from19(v:&SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix,d:u64)->Result<SuggestedFix,()>{if d>128{return Err(())}Ok(SuggestedFix{message:from16(&v.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix7_message,d)?,edits:from10(&v.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix5_edits,d)?,})}
pub(super) fn own19(v:SuggestedFix,d:u64)->Result<SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix,()>{if d>128{return Err(())}Ok(SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix{MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix7_message:own16(v.message,d)?,MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix5_edits:own10(v.edits,d)?,})}
pub(super) fn take19(v:SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix,d:u64)->Result<SuggestedFix,()>{if d>128{return Err(())}Ok(SuggestedFix{message:take16(v.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix7_message,d)?,edits:take10(v.MM2_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix5_edits,d)?,})}
pub(super) fn to20(v:&Diagnostic,d:u64)->Result<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic,()>{if d>128{return Err(())}Ok(SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic{MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic8_severity:to1(&v.severity,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic4_code:to3(&v.code,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_message:to16(&v.message,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_primary:to6(&v.primary,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic6_labels:to9(&v.labels,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_notes:to8(&v.notes,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_fixes:to11(&v.fixes,d)?,})}
pub(super) fn from20(v:&SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic,d:u64)->Result<Diagnostic,()>{if d>128{return Err(())}Ok(Diagnostic{severity:from1(&v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic8_severity,d)?,code:from3(&v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic4_code,d)?,message:from16(&v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_message,d)?,primary:from6(&v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_primary,d)?,labels:from9(&v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic6_labels,d)?,notes:from8(&v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_notes,d)?,fixes:from11(&v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_fixes,d)?,})}
pub(super) fn own20(v:Diagnostic,d:u64)->Result<SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic,()>{if d>128{return Err(())}Ok(SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic{MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic8_severity:own1(v.severity,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic4_code:own3(v.code,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_message:own16(v.message,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_primary:own6(v.primary,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic6_labels:own9(v.labels,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_notes:own8(v.notes,d)?,MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_fixes:own11(v.fixes,d)?,})}
pub(super) fn take20(v:SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic,d:u64)->Result<Diagnostic,()>{if d>128{return Err(())}Ok(Diagnostic{severity:take1(v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic8_severity,d)?,code:take3(v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic4_code,d)?,message:take16(v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_message,d)?,primary:take6(v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic7_primary,d)?,labels:take9(v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic6_labels,d)?,notes:take8(v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_notes,d)?,fixes:take11(v.MM2_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic5_fixes,d)?,})}
pub(super) fn to21(v:&DiagnosticSet,d:u64)->Result<SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,()>{if d>128{return Err(())}Ok(SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet{MM2_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet11_diagnostics:to12(&v.diagnostics,d)?,})}
pub(super) fn from21(v:&SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,d:u64)->Result<DiagnosticSet,()>{if d>128{return Err(())}Ok(DiagnosticSet{diagnostics:from12(&v.MM2_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet11_diagnostics,d)?,})}
pub(super) fn own21(v:DiagnosticSet,d:u64)->Result<SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,()>{if d>128{return Err(())}Ok(SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet{MM2_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet11_diagnostics:own12(v.diagnostics,d)?,})}
pub(super) fn take21(v:SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet,d:u64)->Result<DiagnosticSet,()>{if d>128{return Err(())}Ok(DiagnosticSet{diagnostics:take12(v.MM2_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet11_diagnostics,d)?,})}
pub(super) fn to22(v:&SourceSnapshot,d:u64)->Result<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot,()>{if d>128{return Err(())}Ok(SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot{MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot6_source:to1(&v.source,d)?,MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot5_input:to26(&v.input,d)?,})}
pub(super) fn from22(v:&SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot,d:u64)->Result<SourceSnapshot,()>{if d>128{return Err(())}Ok(SourceSnapshot{source:from1(&v.MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot6_source,d)?,input:from26(&v.MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot5_input,d)?,})}
pub(super) fn own22(v:SourceSnapshot,d:u64)->Result<SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot,()>{if d>128{return Err(())}Ok(SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot{MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot6_source:own1(v.source,d)?,MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot5_input:own26(v.input,d)?,})}
pub(super) fn take22(v:SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot,d:u64)->Result<SourceSnapshot,()>{if d>128{return Err(())}Ok(SourceSnapshot{source:take1(v.MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot6_source,d)?,input:take26(v.MM2_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot5_input,d)?,})}
pub(super) fn to23(v:&provenance::Position,d:u64)->Result<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position,()>{if d>128{return Err(())}Ok(provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position{MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_offset:to2(&v.offset,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position4_line:to2(&v.line,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_column:to2(&v.column,d)?,})}
pub(super) fn from23(v:&provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position,d:u64)->Result<provenance::Position,()>{if d>128{return Err(())}Ok(provenance::Position{offset:from2(&v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_offset,d)?,line:from2(&v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position4_line,d)?,column:from2(&v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_column,d)?,})}
pub(super) fn own23(v:provenance::Position,d:u64)->Result<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position,()>{if d>128{return Err(())}Ok(provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position{MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_offset:own2(v.offset,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position4_line:own2(v.line,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_column:own2(v.column,d)?,})}
pub(super) fn take23(v:provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position,d:u64)->Result<provenance::Position,()>{if d>128{return Err(())}Ok(provenance::Position{offset:take2(v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_offset,d)?,line:take2(v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position4_line,d)?,column:take2(v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position6_column,d)?,})}
pub(super) fn to24(v:&provenance::TextRange,d:u64)->Result<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange,()>{if d>128{return Err(())}Ok(provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange{MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange5_start:to23(&v.start,d)?,MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange3_end:to23(&v.end,d)?,})}
pub(super) fn from24(v:&provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange,d:u64)->Result<provenance::TextRange,()>{if d>128{return Err(())}Ok(provenance::TextRange{start:from23(&v.MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange5_start,d)?,end:from23(&v.MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange3_end,d)?,})}
pub(super) fn own24(v:provenance::TextRange,d:u64)->Result<provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange,()>{if d>128{return Err(())}Ok(provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange{MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange5_start:own23(v.start,d)?,MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange3_end:own23(v.end,d)?,})}
pub(super) fn take24(v:provenance::SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange,d:u64)->Result<provenance::TextRange,()>{if d>128{return Err(())}Ok(provenance::TextRange{start:take23(v.MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange5_start,d)?,end:take23(v.MM2_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange3_end,d)?,})}
pub(super) fn to25(v:&provenance::Location,d:u64)->Result<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,()>{if d>128{return Err(())}Ok(provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location{MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location6_source:to1(&v.source,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_start:to2(&v.start,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location3_end:to2(&v.end,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location4_text:to5(&v.text,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_bytes:to26(&v.bytes,d)?,})}
pub(super) fn from25(v:&provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,d:u64)->Result<provenance::Location,()>{if d>128{return Err(())}Ok(provenance::Location{source:from1(&v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location6_source,d)?,start:from2(&v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_start,d)?,end:from2(&v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location3_end,d)?,text:from5(&v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location4_text,d)?,bytes:from26(&v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_bytes,d)?,})}
pub(super) fn own25(v:provenance::Location,d:u64)->Result<provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,()>{if d>128{return Err(())}Ok(provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location{MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location6_source:own1(v.source,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_start:own2(v.start,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location3_end:own2(v.end,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location4_text:own5(v.text,d)?,MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_bytes:own26(v.bytes,d)?,})}
pub(super) fn take25(v:provenance::SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location,d:u64)->Result<provenance::Location,()>{if d>128{return Err(())}Ok(provenance::Location{source:take1(v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location6_source,d)?,start:take2(v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_start,d)?,end:take2(v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location3_end,d)?,text:take5(v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location4_text,d)?,bytes:take26(v.MM2_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location5_bytes,d)?,})}
pub(super) fn to26(v:&[u8],d:u64)->Result<SdfBytes,()>{if d>128{return Err(())}Ok(SdfBytes::new(v.to_vec()))}
pub(super) fn from26(v:&SdfBytes,d:u64)->Result<Vec<u8>,()>{if d>128{return Err(())}Ok(v.as_slice().to_vec())}
pub(super) fn own26(v:Vec<u8>,d:u64)->Result<SdfBytes,()>{if d>128{return Err(())}Ok(SdfBytes::new(v))}
pub(super) fn take26(v:SdfBytes,d:u64)->Result<Vec<u8>,()>{if d>128{return Err(())}Ok(v.into_vec())}
}
#[allow(non_snake_case)] pub fn make_diagnostic(severity:String,code:Option<String>,message:Message,primary:Option<provenance::Location>,labels:Vec<Label>,notes:Vec<Message>,fixes:Vec<SuggestedFix>)->Diagnostic{let SdfArg0=sdf_projection::own1(severity,0).expect("invalid public native value");let SdfArg1=sdf_projection::own3(code,0).expect("invalid public native value");let SdfArg2=sdf_projection::own16(message,0).expect("invalid public native value");let SdfArg3=sdf_projection::own6(primary,0).expect("invalid public native value");let SdfArg4=sdf_projection::own9(labels,0).expect("invalid public native value");let SdfArg5=sdf_projection::own8(notes,0).expect("invalid public native value");let SdfArg6=sdf_projection::own11(fixes,0).expect("invalid public native value");let SdfResultValue=SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(SdfArg0,SdfArg1,SdfArg2,SdfArg3,SdfArg4,SdfArg5,SdfArg6);sdf_projection::take20(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn make_diagnostic_set(diagnostics:Vec<Diagnostic>)->DiagnosticSet{let SdfArg0=sdf_projection::own12(diagnostics,0).expect("invalid public native value");let SdfResultValue=SdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(SdfArg0);sdf_projection::take21(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn make_label(location:provenance::Location,message:Option<Message>)->Label{let SdfArg0=sdf_projection::own25(location,0).expect("invalid public native value");let SdfArg1=sdf_projection::own4(message,0).expect("invalid public native value");let SdfResultValue=SdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(SdfArg0,SdfArg1);sdf_projection::take17(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn make_message(fallback:String,key:Option<String>,arguments:Vec<MessageArg>)->Message{let SdfArg0=sdf_projection::own1(fallback,0).expect("invalid public native value");let SdfArg1=sdf_projection::own3(key,0).expect("invalid public native value");let SdfArg2=sdf_projection::own7(arguments,0).expect("invalid public native value");let SdfResultValue=SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage(SdfArg0,SdfArg1,SdfArg2);sdf_projection::take16(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn make_message_arg(name:String,value:String)->MessageArg{let SdfArg0=sdf_projection::own1(name,0).expect("invalid public native value");let SdfArg1=sdf_projection::own1(value,0).expect("invalid public native value");let SdfResultValue=SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArg(SdfArg0,SdfArg1);sdf_projection::take15(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn make_source_snapshot(source:String,input:Vec<u8>)->SourceSnapshot{let SdfArg0=sdf_projection::own1(source,0).expect("invalid public native value");let SdfArg1=sdf_projection::own26(input,0).expect("invalid public native value");let SdfResultValue=SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot(SdfArg0,SdfArg1);sdf_projection::take22(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn make_suggested_fix(message:Message,edits:Vec<TextEdit>)->SuggestedFix{let SdfArg0=sdf_projection::own16(message,0).expect("invalid public native value");let SdfArg1=sdf_projection::own10(edits,0).expect("invalid public native value");let SdfResultValue=SdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(SdfArg0,SdfArg1);sdf_projection::take19(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn make_text_edit(location:provenance::Location,replacement:String)->TextEdit{let SdfArg0=sdf_projection::own25(location,0).expect("invalid public native value");let SdfArg1=sdf_projection::own1(replacement,0).expect("invalid public native value");let SdfResultValue=SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(SdfArg0,SdfArg1);sdf_projection::take18(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn render_human(diagnostics:DiagnosticSet,snapshots:Vec<SourceSnapshot>)->Result<String,String>{let SdfArg0=sdf_projection::own21(diagnostics,0).expect("invalid public native value");let SdfArg1=sdf_projection::own13(snapshots,0).expect("invalid public native value");let SdfResultValue=SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman(SdfArg0,SdfArg1);sdf_projection::take14(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn render_json(diagnostics:DiagnosticSet,snapshots:Vec<SourceSnapshot>)->Result<String,String>{let SdfArg0=sdf_projection::own21(diagnostics,0).expect("invalid public native value");let SdfArg1=sdf_projection::own13(snapshots,0).expect("invalid public native value");let SdfResultValue=SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson(SdfArg0,SdfArg1);sdf_projection::take14(SdfResultValue,0).expect("invalid public native value")}
#[allow(non_snake_case)] pub fn write_console(text:String)->(){let SdfArg0=sdf_projection::own1(text,0).expect("invalid public native value");let SdfResultValue=SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(SdfArg0);sdf_projection::take0(SdfResultValue,0).expect("invalid public native value")}

fn sdf_bt_snapshot(source:&[u8], maximum:u64)->Result<SdfBytes,SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit> {
    let n=source.len() as u64;
    if n>maximum {return Err(SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(n,maximum));}
    Ok(SdfBytes::new(source.to_vec()))
}
fn sdf_bt_decode(source:SdfBytes, maximum:u64)->Result<String,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> {
    let source=source.as_slice();let n=source.len() as u64;
    if n>maximum {return Err(SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(n,maximum));}
    std::str::from_utf8(source).map(str::to_owned).map_err(|e|SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(e.valid_up_to() as u64))
}
fn sdf_bt_encode(source:String, maximum:u64)->Result<SdfBytes,SdfTN1_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure> {
    let n=source.len() as u64;
    if n>maximum {return Err(SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(n,maximum));}
    Ok(SdfBytes::new(source.into_bytes()))
}
