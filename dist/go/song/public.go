package core_diag
import (
"unicode/utf8"
__sdf_runtime "github.com/system-design-foundry/provenance/dist/go/song-runtime"
)
func __sdf_public_character(value rune) rune {
    if !utf8.ValidRune(value) { panic(__sdf_runtime.SdfTrap{}) }
    return value
}
func __sdf_public_string(value string) string {
    if !utf8.ValidString(value) { panic(__sdf_runtime.SdfTrap{}) }
    return value
}
func __sdf_public_sequence[A, B any](value []A, convert func(A) B) []B {
    copied := make([]B, len(value))
    for i, item := range value { copied[i] = convert(item) }
    return copied
}
func __sdf_public_in_maybe[A, B any](value __sdf_runtime.SdfPresence[A], convert func(A) B) __sdf_maybe[B] {
    if value.Present { return __sdf_maybe[B]{sdf_tag: 1, sdf_payload: convert(value.Value)} }
    return __sdf_maybe[B]{}
}
func __sdf_public_out_maybe[A, B any](value __sdf_maybe[A], convert func(A) B) __sdf_runtime.SdfPresence[B] {
    if value.sdf_tag == 1 { return __sdf_runtime.SdfPresence[B]{Present: true, Value: convert(value.sdf_payload)} }
    return __sdf_runtime.SdfPresence[B]{}
}
func __sdf_public_in_result[A, E, B, F any](value __sdf_runtime.SdfResult[A, E],
    success func(A) B, failure func(E) F) __sdf_outcome[B, F] {
    if value.IsOk { return __sdf_outcome[B, F]{sdf_tag: 1, sdf_success: success(value.Value)} }
    return __sdf_outcome[B, F]{sdf_tag: 2, sdf_failure: failure(value.Error)}
}
func __sdf_public_out_result[A, E, B, F any](value __sdf_outcome[A, E],
    success func(A) B, failure func(E) F) __sdf_runtime.SdfResult[B, F] {
    switch value.sdf_tag {
    case 1: return __sdf_runtime.SdfResult[B, F]{IsOk: true, Value: success(value.sdf_success)}
    case 2: return __sdf_runtime.SdfResult[B, F]{Error: failure(value.sdf_failure)}
    default: panic(__sdf_runtime.SdfTrap{})
    }
}


type MessageArg struct {
Name string
Value string
}
func __sdf_public_in_311(value MessageArg) __sdf_public_type_311 {
return __sdf_public_type_311{
__sdf_field_312: __sdf_public_string(value.Name),
__sdf_field_313: __sdf_public_string(value.Value),
}
}
func __sdf_public_out_311(value __sdf_public_type_311) MessageArg {
return MessageArg{
Name: __sdf_public_string(value.__sdf_field_312),
Value: __sdf_public_string(value.__sdf_field_313),
}
}
type Message struct {
Fallback string
Key __sdf_runtime.SdfPresence[string]
Arguments []MessageArg
}
func __sdf_public_in_314(value Message) __sdf_public_type_314 {
return __sdf_public_type_314{
__sdf_field_315: __sdf_public_string(value.Fallback),
__sdf_field_316: __sdf_public_in_maybe(value.Key, func(value string) string { return __sdf_public_string(value) }),
__sdf_field_317: __sdf_public_sequence(value.Arguments, func(value MessageArg) __sdf_public_type_311 { return __sdf_public_in_311(value) }),
}
}
func __sdf_public_out_314(value __sdf_public_type_314) Message {
return Message{
Fallback: __sdf_public_string(value.__sdf_field_315),
Key: __sdf_public_out_maybe(value.__sdf_field_316, func(value string) string { return __sdf_public_string(value) }),
Arguments: __sdf_public_sequence(value.__sdf_field_317, func(value __sdf_public_type_311) MessageArg { return __sdf_public_out_311(value) }),
}
}
type Label struct {
Location __sdf_public_native_type_690
Message __sdf_runtime.SdfPresence[Message]
}
func __sdf_public_in_318(value Label) __sdf_public_type_318 {
return __sdf_public_type_318{
__sdf_field_319: __sdf_public_in_690(value.Location),
__sdf_field_320: __sdf_public_in_maybe(value.Message, func(value Message) __sdf_public_type_314 { return __sdf_public_in_314(value) }),
}
}
func __sdf_public_out_318(value __sdf_public_type_318) Label {
return Label{
Location: __sdf_public_out_690(value.__sdf_field_319),
Message: __sdf_public_out_maybe(value.__sdf_field_320, func(value __sdf_public_type_314) Message { return __sdf_public_out_314(value) }),
}
}
type TextEdit struct {
Location __sdf_public_native_type_690
Replacement string
}
func __sdf_public_in_321(value TextEdit) __sdf_public_type_321 {
return __sdf_public_type_321{
__sdf_field_322: __sdf_public_in_690(value.Location),
__sdf_field_323: __sdf_public_string(value.Replacement),
}
}
func __sdf_public_out_321(value __sdf_public_type_321) TextEdit {
return TextEdit{
Location: __sdf_public_out_690(value.__sdf_field_322),
Replacement: __sdf_public_string(value.__sdf_field_323),
}
}
type SuggestedFix struct {
Message Message
Edits []TextEdit
}
func __sdf_public_in_324(value SuggestedFix) __sdf_public_type_324 {
return __sdf_public_type_324{
__sdf_field_325: __sdf_public_in_314(value.Message),
__sdf_field_326: __sdf_public_sequence(value.Edits, func(value TextEdit) __sdf_public_type_321 { return __sdf_public_in_321(value) }),
}
}
func __sdf_public_out_324(value __sdf_public_type_324) SuggestedFix {
return SuggestedFix{
Message: __sdf_public_out_314(value.__sdf_field_325),
Edits: __sdf_public_sequence(value.__sdf_field_326, func(value __sdf_public_type_321) TextEdit { return __sdf_public_out_321(value) }),
}
}
type Diagnostic struct {
Severity string
Code __sdf_runtime.SdfPresence[string]
Message Message
Primary __sdf_runtime.SdfPresence[__sdf_public_native_type_690]
Labels []Label
Notes []Message
Fixes []SuggestedFix
}
func __sdf_public_in_327(value Diagnostic) __sdf_public_type_327 {
return __sdf_public_type_327{
__sdf_field_328: __sdf_public_string(value.Severity),
__sdf_field_329: __sdf_public_in_maybe(value.Code, func(value string) string { return __sdf_public_string(value) }),
__sdf_field_330: __sdf_public_in_314(value.Message),
__sdf_field_331: __sdf_public_in_maybe(value.Primary, func(value __sdf_public_native_type_690) __sdf_public_type_690 { return __sdf_public_in_690(value) }),
__sdf_field_332: __sdf_public_sequence(value.Labels, func(value Label) __sdf_public_type_318 { return __sdf_public_in_318(value) }),
__sdf_field_333: __sdf_public_sequence(value.Notes, func(value Message) __sdf_public_type_314 { return __sdf_public_in_314(value) }),
__sdf_field_334: __sdf_public_sequence(value.Fixes, func(value SuggestedFix) __sdf_public_type_324 { return __sdf_public_in_324(value) }),
}
}
func __sdf_public_out_327(value __sdf_public_type_327) Diagnostic {
return Diagnostic{
Severity: __sdf_public_string(value.__sdf_field_328),
Code: __sdf_public_out_maybe(value.__sdf_field_329, func(value string) string { return __sdf_public_string(value) }),
Message: __sdf_public_out_314(value.__sdf_field_330),
Primary: __sdf_public_out_maybe(value.__sdf_field_331, func(value __sdf_public_type_690) __sdf_public_native_type_690 { return __sdf_public_out_690(value) }),
Labels: __sdf_public_sequence(value.__sdf_field_332, func(value __sdf_public_type_318) Label { return __sdf_public_out_318(value) }),
Notes: __sdf_public_sequence(value.__sdf_field_333, func(value __sdf_public_type_314) Message { return __sdf_public_out_314(value) }),
Fixes: __sdf_public_sequence(value.__sdf_field_334, func(value __sdf_public_type_324) SuggestedFix { return __sdf_public_out_324(value) }),
}
}
type DiagnosticSet struct {
Diagnostics []Diagnostic
}
func __sdf_public_in_335(value DiagnosticSet) __sdf_public_type_335 {
return __sdf_public_type_335{
__sdf_field_336: __sdf_public_sequence(value.Diagnostics, func(value Diagnostic) __sdf_public_type_327 { return __sdf_public_in_327(value) }),
}
}
func __sdf_public_out_335(value __sdf_public_type_335) DiagnosticSet {
return DiagnosticSet{
Diagnostics: __sdf_public_sequence(value.__sdf_field_336, func(value __sdf_public_type_327) Diagnostic { return __sdf_public_out_327(value) }),
}
}
type SourceSnapshot struct {
Source string
Input []byte
}
func __sdf_public_in_337(value SourceSnapshot) __sdf_public_type_337 {
return __sdf_public_type_337{
__sdf_field_338: __sdf_public_string(value.Source),
__sdf_field_339: append([]byte(nil), value.Input...),
}
}
func __sdf_public_out_337(value __sdf_public_type_337) SourceSnapshot {
return SourceSnapshot{
Source: __sdf_public_string(value.__sdf_field_338),
Input: append([]byte(nil), value.__sdf_field_339...),
}
}
func MakeMessageArg(arg_237 string, arg_238 string) MessageArg { return __sdf_public_out_311(__sdf_public_fn_360(__sdf_public_string(arg_237), __sdf_public_string(arg_238))) }
func MakeMessage(arg_239 string, arg_240 __sdf_runtime.SdfPresence[string], arg_241 []MessageArg) Message { return __sdf_public_out_314(__sdf_public_fn_361(__sdf_public_string(arg_239), __sdf_public_in_maybe(arg_240, func(value string) string { return __sdf_public_string(value) }), __sdf_public_sequence(arg_241, func(value MessageArg) __sdf_public_type_311 { return __sdf_public_in_311(value) }))) }
func MakeLabel(arg_242 __sdf_public_native_type_690, arg_243 __sdf_runtime.SdfPresence[Message]) Label { return __sdf_public_out_318(__sdf_public_fn_362(__sdf_public_in_690(arg_242), __sdf_public_in_maybe(arg_243, func(value Message) __sdf_public_type_314 { return __sdf_public_in_314(value) }))) }
func MakeTextEdit(arg_244 __sdf_public_native_type_690, arg_245 string) TextEdit { return __sdf_public_out_321(__sdf_public_fn_363(__sdf_public_in_690(arg_244), __sdf_public_string(arg_245))) }
func MakeSuggestedFix(arg_246 Message, arg_247 []TextEdit) SuggestedFix { return __sdf_public_out_324(__sdf_public_fn_364(__sdf_public_in_314(arg_246), __sdf_public_sequence(arg_247, func(value TextEdit) __sdf_public_type_321 { return __sdf_public_in_321(value) }))) }
func MakeDiagnostic(arg_248 string, arg_249 __sdf_runtime.SdfPresence[string], arg_250 Message, arg_251 __sdf_runtime.SdfPresence[__sdf_public_native_type_690], arg_252 []Label, arg_253 []Message, arg_254 []SuggestedFix) Diagnostic { return __sdf_public_out_327(__sdf_public_fn_365(__sdf_public_string(arg_248), __sdf_public_in_maybe(arg_249, func(value string) string { return __sdf_public_string(value) }), __sdf_public_in_314(arg_250), __sdf_public_in_maybe(arg_251, func(value __sdf_public_native_type_690) __sdf_public_type_690 { return __sdf_public_in_690(value) }), __sdf_public_sequence(arg_252, func(value Label) __sdf_public_type_318 { return __sdf_public_in_318(value) }), __sdf_public_sequence(arg_253, func(value Message) __sdf_public_type_314 { return __sdf_public_in_314(value) }), __sdf_public_sequence(arg_254, func(value SuggestedFix) __sdf_public_type_324 { return __sdf_public_in_324(value) }))) }
func MakeDiagnosticSet(arg_255 []Diagnostic) DiagnosticSet { return __sdf_public_out_335(__sdf_public_fn_366(__sdf_public_sequence(arg_255, func(value Diagnostic) __sdf_public_type_327 { return __sdf_public_in_327(value) }))) }
func MakeSourceSnapshot(arg_256 string, arg_257 []byte) SourceSnapshot { return __sdf_public_out_337(__sdf_public_fn_367(__sdf_public_string(arg_256), append([]byte(nil), arg_257...))) }
func RenderHuman(arg_278 DiagnosticSet, arg_279 []SourceSnapshot) __sdf_runtime.SdfResult[string, string] { return __sdf_public_out_result(__sdf_public_fn_374(__sdf_public_in_335(arg_278), __sdf_public_sequence(arg_279, func(value SourceSnapshot) __sdf_public_type_337 { return __sdf_public_in_337(value) })), func(value string) string { return __sdf_public_string(value) }, func(value string) string { return __sdf_public_string(value) }) }
func RenderJson(arg_282 DiagnosticSet, arg_283 []SourceSnapshot) __sdf_runtime.SdfResult[string, string] { return __sdf_public_out_result(__sdf_public_fn_375(__sdf_public_in_335(arg_282), __sdf_public_sequence(arg_283, func(value SourceSnapshot) __sdf_public_type_337 { return __sdf_public_in_337(value) })), func(value string) string { return __sdf_public_string(value) }, func(value string) string { return __sdf_public_string(value) }) }
func WriteConsole(arg_286 string) struct{} { return __sdf_public_fn_376(__sdf_public_string(arg_286)) }
