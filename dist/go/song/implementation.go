package core_diag
import "fmt"
import "math"
import "os"
import "unicode/utf8"
import __sdf_dependency_0 "github.com/system-design-foundry/provenance/dist/go/song"
import __sdf_runtime "github.com/system-design-foundry/provenance/dist/go/song-runtime"
var _ = utf8.ValidString
func __sdf_write_line(value string) { fmt.Println(value) }
func __sdf_write_error(value string) { fmt.Fprintln(os.Stderr, value) }
type __sdf_maybe[T any] struct {
    sdf_tag uint8
    sdf_payload T
}
type __sdf_outcome[T, E any] struct {
    sdf_tag uint8
    sdf_success T
    sdf_failure E
}
type __sdf_public_type_2 struct {
__sdf_field_0 uint64
__sdf_field_1 uint64
}
type __sdf_public_type_4 struct {
__sdf_field_3 uint64
}
type __sdf_public_type_7 struct {
sdf_tag uint64
sdf_variant_5 __sdf_public_type_2
sdf_variant_6 __sdf_public_type_4
}
type __sdf_public_type_311 struct {
__sdf_field_312 string
__sdf_field_313 string
}
type __sdf_public_type_314 struct {
__sdf_field_315 string
__sdf_field_316 __sdf_maybe[string]
__sdf_field_317 []__sdf_public_type_311
}
type __sdf_public_type_318 struct {
__sdf_field_319 __sdf_public_type_690
__sdf_field_320 __sdf_maybe[__sdf_public_type_314]
}
type __sdf_public_type_321 struct {
__sdf_field_322 __sdf_public_type_690
__sdf_field_323 string
}
type __sdf_public_type_324 struct {
__sdf_field_325 __sdf_public_type_314
__sdf_field_326 []__sdf_public_type_321
}
type __sdf_public_type_327 struct {
__sdf_field_328 string
__sdf_field_329 __sdf_maybe[string]
__sdf_field_330 __sdf_public_type_314
__sdf_field_331 __sdf_maybe[__sdf_public_type_690]
__sdf_field_332 []__sdf_public_type_318
__sdf_field_333 []__sdf_public_type_314
__sdf_field_334 []__sdf_public_type_324
}
type __sdf_public_type_335 struct {
__sdf_field_336 []__sdf_public_type_327
}
type __sdf_public_type_337 struct {
__sdf_field_338 string
__sdf_field_339 []byte
}
type __sdf_public_type_340 struct {
__sdf_field_341 __sdf_public_type_690
__sdf_field_342 __sdf_maybe[__sdf_public_type_690]
}
type __sdf_public_type_688 struct {
__sdf_field_705 string
__sdf_field_706 string
__sdf_field_707 string
}
type __sdf_public_type_689 struct {
__sdf_field_708 __sdf_public_type_688
__sdf_field_709 string
__sdf_field_710 []__sdf_public_type_690
__sdf_field_711 []__sdf_public_type_692
}
type __sdf_public_type_690 struct {
__sdf_field_712 string
__sdf_field_713 uint64
__sdf_field_714 uint64
__sdf_field_715 __sdf_maybe[__sdf_public_type_693]
__sdf_field_716 []byte
}
type __sdf_public_type_691 struct {
__sdf_field_717 uint64
__sdf_field_718 uint64
__sdf_field_719 uint64
}
type __sdf_public_type_692 struct {
__sdf_field_720 string
__sdf_field_721 __sdf_public_type_688
}
type __sdf_public_type_693 struct {
__sdf_field_722 __sdf_public_type_691
__sdf_field_723 __sdf_public_type_691
}
type __sdf_integer interface { ~int8 | ~uint8 | ~int16 | ~uint16 | ~int32 | ~uint32 | ~int64 | ~uint64 }
func __sdf_bit_operand[T __sdf_integer](value T) T { return value }
func __sdf_shift_count(count, width uint32) uint32 {
    if count >= width { panic("integer shift out of range") }
    return count
}
func __sdf_logical_shift[S ~int8 | ~int16 | ~int32 | ~int64, U ~uint8 | ~uint16 | ~uint32 | ~uint64](value S, count uint32) S {
    return S(U(value) >> count)
}
func __sdf_integer_convert[To __sdf_integer, From __sdf_integer](value From) To {
    result := To(value)
    if (value < 0) != (result < 0) || From(result) != value { panic("integer conversion out of range") }
    return result
}
func __sdf_integer_op[T __sdf_integer](left, right T, operation byte) T {
    switch operation {
    case '+':
        result := left + right
        if (right > 0 && result < left) || (right < 0 && result > left) { panic("integer overflow") }
        return result
    case '-':
        result := left - right
        if (right > 0 && result > left) || (right < 0 && result < left) { panic("integer overflow") }
        return result
    case '*':
        result := left * right
        if (right != 0 && result / right != left) || (left < 0 && right < 0 && result < 0) {
            panic("integer overflow")
        }
        return result
    default:
        if right == 0 { panic("integer division by zero") }
        if left < 0 && -left == left && right < 0 && right + 1 == 0 { panic("integer overflow") }
        if operation == '/' { return left / right }
        return left % right
    }
}

func __sdf_f32(value float32) float32 {
    if math.IsNaN(float64(value)) { return math.Float32frombits(0x7fc00000) }
    return value
}
func __sdf_f64(value float64) float64 {
    if math.IsNaN(value) { return math.Float64frombits(0x7ff8000000000000) }
    return value
}
func __sdf_float_nan(value float64) bool { return math.IsNaN(value) }
func __sdf_float_infinite(value float64) bool { return math.IsInf(value, 0) }
func __sdf_float_finite(value float64) bool { return !math.IsNaN(value) && !math.IsInf(value, 0) }
func __sdf_float_negative(value float64) bool { return !math.IsNaN(value) && math.Signbit(value) }
func __sdf_float_to_integer(value, lower, upper float64) float64 {
    truncated := math.Trunc(value)
    if !(truncated >= lower && truncated < upper) { panic("floating conversion out of range") }
    return truncated
}
func __sdf_character(value uint32) rune {
    converted := rune(value)
    if !utf8.ValidRune(converted) { panic("invalid Unicode scalar") }
    return converted
}
func __sdf_bytes_len(value []byte) uint64 { return uint64(len(value)) }
func __sdf_bytes_read(value []byte, index uint64) byte { return value[index] }
func __sdf_bytes_copy(value []byte) []byte { return append([]byte{}, value...) }
func __sdf_bytes_slice(value []byte, offset, length uint64) []byte {
    size := uint64(len(value))
    if offset > size || length > size - offset { panic("byte slice out of range") }
    return __sdf_bytes_copy(value[offset:offset + length])
}
func __sdf_bytes_concat(left, right []byte) []byte {
    size := len(left) + len(right)
    if size < 0 { panic("byte length overflow") }
    result := make([]byte, size)
    copy(result, left)
    copy(result[len(left):], right)
    return result
}
func __sdf_bytes_equal(left, right []byte) bool {
    if len(left) != len(right) { return false }
    for i := range left { if left[i] != right[i] { return false } }
    return true
}
func __sdf_bytes_allocate(length uint64) []byte {
    if length > __sdf_maxAllocationBytes || length > uint64(^uint(0) >> 1) { panic("byte allocation out of range") }
    return make([]byte, int(length))
}
func __sdf_bytes_buffer_len(value []byte) uint64 { return __sdf_bytes_len(value) }
func __sdf_bytes_buffer_read(index uint64, value []byte) byte { return __sdf_bytes_read(value, index) }
func __sdf_bytes_buffer_write(value []byte, index uint64, item byte) { value[index] = item }
func __sdf_bytes_buffer_slice(value []byte, offset, length uint64) []byte {
    size := uint64(len(value))
    if offset > size || length > size - offset { panic("byte slice out of range") }
    end := offset + length
    return value[offset:end:end]
}
func __sdf_bytes_concat_buffer(left, right []byte) []byte { return __sdf_bytes_concat(left, right) }

func __sdf_maybe_copy[T any](option __sdf_maybe[T], copyItem func(T) T) __sdf_maybe[T] {
    if option.sdf_tag == 0 { return option }
    return __sdf_maybe[T]{sdf_tag: 1, sdf_payload: copyItem(option.sdf_payload)}
}
func __sdf_maybe_copy_plain[T any](option __sdf_maybe[T]) __sdf_maybe[T] {
    if option.sdf_tag == 0 { return option }
    return __sdf_maybe[T]{sdf_tag: 1, sdf_payload: option.sdf_payload}
}
func __sdf_maybe_equal[T any](left __sdf_maybe[T], right __sdf_maybe[T], same func(T,T) bool) bool {
    return left.sdf_tag == right.sdf_tag && (left.sdf_tag == 0 || same(left.sdf_payload,right.sdf_payload))
}
func __sdf_borrow_temporary[T any](value T) *T { return &value }
type __sdf_value_slot[T any] struct {
    local *T
    readNative func() T
    writeNative func(T)
}
func __sdf_bound_slot[T any](value *T) __sdf_value_slot[T] { return __sdf_value_slot[T]{local: value} }
func (slot __sdf_value_slot[T]) read() T {
    if slot.local != nil { return *slot.local }
    return slot.readNative()
}
func (slot __sdf_value_slot[T]) write(value T) {
    if slot.local != nil { *slot.local = value; return }
    slot.writeNative(value)
}
func __sdf_project_slot[A, B any](slot __sdf_value_slot[A], read func(A) B, replace func(A, B) A) __sdf_value_slot[B] {
    return __sdf_value_slot[B]{
        readNative: func() B { return read(slot.read()) },
        writeNative: func(value B) { slot.write(replace(slot.read(), value)) },
    }
}
func __sdf_outcome_copy[T, E any](value __sdf_outcome[T,E], good func(T) T, bad func(E) E) __sdf_outcome[T,E] {
    switch value.sdf_tag {
    case 1: return __sdf_outcome[T,E]{sdf_tag: 1, sdf_success: good(value.sdf_success)}
    case 2: return __sdf_outcome[T,E]{sdf_tag: 2, sdf_failure: bad(value.sdf_failure)}
    default: panic("invalid outcome tag")
    }
}
func __sdf_outcome_equal[T, E any](a,b __sdf_outcome[T,E], good func(T,T) bool, bad func(E,E) bool) bool {
    return a.sdf_tag == b.sdf_tag && ((a.sdf_tag == 1 && good(a.sdf_success,b.sdf_success)) ||
        (a.sdf_tag == 2 && bad(a.sdf_failure,b.sdf_failure)))
}
type __sdf_function_return[T any] struct { token *byte; value T }
type __sdf_control_transfer interface { sdfControlTransfer() }
func (__sdf_function_return[T]) sdfControlTransfer() {}
func __sdf_with_return[T any](body func(*byte) T) (value T) {
    token := new(byte)
    defer func() {
        if reason := recover(); reason != nil {
            if transfer, ok := reason.(__sdf_function_return[T]); ok && transfer.token == token {
                value = transfer.value
                return
            }
            panic(reason)
        }
    }()
    return body(token)
}
type __sdf_loop_transfer struct { token *byte; action uint8 }
func (__sdf_loop_transfer) sdfControlTransfer() {}
func __sdf_loop_phase(token *byte, body func() uint8) (action uint8) {
    defer func() {
        if reason := recover(); reason != nil {
            if transfer, ok := reason.(__sdf_loop_transfer); ok && transfer.token == token {
                action = transfer.action
                return
            }
            panic(reason)
        }
    }()
    return body()
}

const __sdf_maxSequenceElements uint64 = 18446744073709551615
const __sdf_maxAllocationBytes uint64 = 18446744073709551615
func __sdf_seq_len[T any](items []T) uint64 { return uint64(len(items)) }
func __sdf_seq_read[T any](items []T, index uint64) T { return items[index] }
func __sdf_seq_optional[T any](items []T, index uint64) __sdf_maybe[T] {
    if index < uint64(len(items)) { return __sdf_maybe[T]{sdf_tag: 1, sdf_payload: items[index]} }
    return __sdf_maybe[T]{}
}
func __sdf_seq_or_else[T any](items []T, index uint64, otherwise func() T) T {
    if index < uint64(len(items)) { return items[index] }
    return otherwise()
}
func __sdf_seq_generate[T any](count uint64, element func(uint64) T) []T {
    const pointerSize uint64 = 4 << (^uint(0) >> 63)
    if count > uint64(^uint(0) >> 1) || count > __sdf_maxSequenceElements ||
        count > __sdf_maxAllocationBytes / pointerSize { panic("sequence length out of range") }
    items := make([]T, int(count))
    for i := range items { items[i] = element(uint64(i)) }
    return items
}
func __sdf_copy_value[T any](value T) T { return value }
func __sdf_seq_copy[T any](items []T, copyItem func(T) T) []T {
    result := make([]T, len(items))
    for i, item := range items { result[i] = copyItem(item) }
    return result
}
func __sdf_seq_copy_plain[T any](items []T) []T {
    result := make([]T, len(items))
    copy(result, items)
    return result
}
func __sdf_seq_equal[T any](left []T, right []T, same func(T, T) bool) bool {
    if len(left) != len(right) { return false }
    for i, item := range left { if !same(item, right[i]) { return false } }
    return true
}
func __sdf_project_index[T any](values []T, index uint64) *T {
    return &values[index]
}
func __sdf_seq_replace[T any](values []T, index uint64, value T) []T {
    result := append([]T(nil), values...)
    result[index] = value
    return result
}

func __sdf_nominal_equal_2(sdf_left __sdf_public_type_2, sdf_right __sdf_public_type_2) bool {
    return true && ((sdf_left).__sdf_field_0 == (sdf_right).__sdf_field_0) && ((sdf_left).__sdf_field_1 == (sdf_right).__sdf_field_1);
  }
func __sdf_nominal_equal_4(sdf_left __sdf_public_type_4, sdf_right __sdf_public_type_4) bool {
    return true && ((sdf_left).__sdf_field_3 == (sdf_right).__sdf_field_3);
  }
func __sdf_nominal_equal_7(sdf_left __sdf_public_type_7, sdf_right __sdf_public_type_7) bool {
    var sdf_first = sdf_left;
    _ = sdf_first;
    var sdf_second = sdf_right;
    _ = sdf_second;
switch ((sdf_first).sdf_tag) {
case 6: return (sdf_second).sdf_tag == 6 && __sdf_nominal_equal_2((sdf_first).sdf_variant_5, (sdf_second).sdf_variant_5);
case 7: return (sdf_second).sdf_tag == 7 && __sdf_nominal_equal_4((sdf_first).sdf_variant_6, (sdf_second).sdf_variant_6);
}
return false;
  }
func __sdf_nominal_equal_311(sdf_left __sdf_public_type_311, sdf_right __sdf_public_type_311) bool {
    return true && ((sdf_left).__sdf_field_312 == (sdf_right).__sdf_field_312) && ((sdf_left).__sdf_field_313 == (sdf_right).__sdf_field_313);
  }
func __sdf_nominal_equal_314(sdf_left __sdf_public_type_314, sdf_right __sdf_public_type_314) bool {
    return true && ((sdf_left).__sdf_field_315 == (sdf_right).__sdf_field_315) && __sdf_maybe_equal((sdf_left).__sdf_field_316, (sdf_right).__sdf_field_316, func(__sdf_a_0 string, __sdf_b_0 string) bool {
    return (__sdf_a_0 == __sdf_b_0);
}) && __sdf_seq_equal((sdf_left).__sdf_field_317, (sdf_right).__sdf_field_317, func(__sdf_a_0 __sdf_public_type_311, __sdf_b_0 __sdf_public_type_311) bool {
    return __sdf_nominal_equal_311(__sdf_a_0, __sdf_b_0);
});
  }
func __sdf_nominal_equal_318(sdf_left __sdf_public_type_318, sdf_right __sdf_public_type_318) bool {
    return true && __sdf_nominal_equal_690((sdf_left).__sdf_field_319, (sdf_right).__sdf_field_319) && __sdf_maybe_equal((sdf_left).__sdf_field_320, (sdf_right).__sdf_field_320, func(__sdf_a_0 __sdf_public_type_314, __sdf_b_0 __sdf_public_type_314) bool {
    return __sdf_nominal_equal_314(__sdf_a_0, __sdf_b_0);
});
  }
func __sdf_nominal_equal_321(sdf_left __sdf_public_type_321, sdf_right __sdf_public_type_321) bool {
    return true && __sdf_nominal_equal_690((sdf_left).__sdf_field_322, (sdf_right).__sdf_field_322) && ((sdf_left).__sdf_field_323 == (sdf_right).__sdf_field_323);
  }
func __sdf_nominal_equal_324(sdf_left __sdf_public_type_324, sdf_right __sdf_public_type_324) bool {
    return true && __sdf_nominal_equal_314((sdf_left).__sdf_field_325, (sdf_right).__sdf_field_325) && __sdf_seq_equal((sdf_left).__sdf_field_326, (sdf_right).__sdf_field_326, func(__sdf_a_0 __sdf_public_type_321, __sdf_b_0 __sdf_public_type_321) bool {
    return __sdf_nominal_equal_321(__sdf_a_0, __sdf_b_0);
});
  }
func __sdf_nominal_equal_327(sdf_left __sdf_public_type_327, sdf_right __sdf_public_type_327) bool {
    return true && ((sdf_left).__sdf_field_328 == (sdf_right).__sdf_field_328) && __sdf_maybe_equal((sdf_left).__sdf_field_329, (sdf_right).__sdf_field_329, func(__sdf_a_0 string, __sdf_b_0 string) bool {
    return (__sdf_a_0 == __sdf_b_0);
}) && __sdf_nominal_equal_314((sdf_left).__sdf_field_330, (sdf_right).__sdf_field_330) && __sdf_maybe_equal((sdf_left).__sdf_field_331, (sdf_right).__sdf_field_331, func(__sdf_a_0 __sdf_public_type_690, __sdf_b_0 __sdf_public_type_690) bool {
    return __sdf_nominal_equal_690(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((sdf_left).__sdf_field_332, (sdf_right).__sdf_field_332, func(__sdf_a_0 __sdf_public_type_318, __sdf_b_0 __sdf_public_type_318) bool {
    return __sdf_nominal_equal_318(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((sdf_left).__sdf_field_333, (sdf_right).__sdf_field_333, func(__sdf_a_0 __sdf_public_type_314, __sdf_b_0 __sdf_public_type_314) bool {
    return __sdf_nominal_equal_314(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((sdf_left).__sdf_field_334, (sdf_right).__sdf_field_334, func(__sdf_a_0 __sdf_public_type_324, __sdf_b_0 __sdf_public_type_324) bool {
    return __sdf_nominal_equal_324(__sdf_a_0, __sdf_b_0);
});
  }
func __sdf_nominal_equal_335(sdf_left __sdf_public_type_335, sdf_right __sdf_public_type_335) bool {
    return true && __sdf_seq_equal((sdf_left).__sdf_field_336, (sdf_right).__sdf_field_336, func(__sdf_a_0 __sdf_public_type_327, __sdf_b_0 __sdf_public_type_327) bool {
    return __sdf_nominal_equal_327(__sdf_a_0, __sdf_b_0);
});
  }
func __sdf_nominal_equal_337(sdf_left __sdf_public_type_337, sdf_right __sdf_public_type_337) bool {
    return true && ((sdf_left).__sdf_field_338 == (sdf_right).__sdf_field_338) && __sdf_bytes_equal((sdf_left).__sdf_field_339, (sdf_right).__sdf_field_339);
  }
func __sdf_nominal_equal_340(sdf_left __sdf_public_type_340, sdf_right __sdf_public_type_340) bool {
    return true && __sdf_nominal_equal_690((sdf_left).__sdf_field_341, (sdf_right).__sdf_field_341) && __sdf_maybe_equal((sdf_left).__sdf_field_342, (sdf_right).__sdf_field_342, func(__sdf_a_0 __sdf_public_type_690, __sdf_b_0 __sdf_public_type_690) bool {
    return __sdf_nominal_equal_690(__sdf_a_0, __sdf_b_0);
});
  }
func __sdf_nominal_equal_688(sdf_left __sdf_public_type_688, sdf_right __sdf_public_type_688) bool {
    return true && ((sdf_left).__sdf_field_705 == (sdf_right).__sdf_field_705) && ((sdf_left).__sdf_field_706 == (sdf_right).__sdf_field_706) && ((sdf_left).__sdf_field_707 == (sdf_right).__sdf_field_707);
  }
func __sdf_nominal_equal_689(sdf_left __sdf_public_type_689, sdf_right __sdf_public_type_689) bool {
    return true && __sdf_nominal_equal_688((sdf_left).__sdf_field_708, (sdf_right).__sdf_field_708) && ((sdf_left).__sdf_field_709 == (sdf_right).__sdf_field_709) && __sdf_seq_equal((sdf_left).__sdf_field_710, (sdf_right).__sdf_field_710, func(__sdf_a_0 __sdf_public_type_690, __sdf_b_0 __sdf_public_type_690) bool {
    return __sdf_nominal_equal_690(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((sdf_left).__sdf_field_711, (sdf_right).__sdf_field_711, func(__sdf_a_0 __sdf_public_type_692, __sdf_b_0 __sdf_public_type_692) bool {
    return __sdf_nominal_equal_692(__sdf_a_0, __sdf_b_0);
});
  }
func __sdf_nominal_equal_690(sdf_left __sdf_public_type_690, sdf_right __sdf_public_type_690) bool {
    return true && ((sdf_left).__sdf_field_712 == (sdf_right).__sdf_field_712) && ((sdf_left).__sdf_field_713 == (sdf_right).__sdf_field_713) && ((sdf_left).__sdf_field_714 == (sdf_right).__sdf_field_714) && __sdf_maybe_equal((sdf_left).__sdf_field_715, (sdf_right).__sdf_field_715, func(__sdf_a_0 __sdf_public_type_693, __sdf_b_0 __sdf_public_type_693) bool {
    return __sdf_nominal_equal_693(__sdf_a_0, __sdf_b_0);
}) && __sdf_bytes_equal((sdf_left).__sdf_field_716, (sdf_right).__sdf_field_716);
  }
func __sdf_nominal_equal_691(sdf_left __sdf_public_type_691, sdf_right __sdf_public_type_691) bool {
    return true && ((sdf_left).__sdf_field_717 == (sdf_right).__sdf_field_717) && ((sdf_left).__sdf_field_718 == (sdf_right).__sdf_field_718) && ((sdf_left).__sdf_field_719 == (sdf_right).__sdf_field_719);
  }
func __sdf_nominal_equal_692(sdf_left __sdf_public_type_692, sdf_right __sdf_public_type_692) bool {
    return true && ((sdf_left).__sdf_field_720 == (sdf_right).__sdf_field_720) && __sdf_nominal_equal_688((sdf_left).__sdf_field_721, (sdf_right).__sdf_field_721);
  }
func __sdf_nominal_equal_693(sdf_left __sdf_public_type_693, sdf_right __sdf_public_type_693) bool {
    return true && __sdf_nominal_equal_691((sdf_left).__sdf_field_722, (sdf_right).__sdf_field_722) && __sdf_nominal_equal_691((sdf_left).__sdf_field_723, (sdf_right).__sdf_field_723);
  }

var _ = __sdf_runtime.SdfTrap{}

func __sdf_public_in_690(value __sdf_dependency_0.Location) __sdf_public_type_690 {
return __sdf_public_type_690{
__sdf_field_712: __sdf_public_string(value.Source),
__sdf_field_713: value.Start,
__sdf_field_714: value.End,
__sdf_field_715: __sdf_public_in_maybe(value.Text, func(value __sdf_dependency_0.TextRange) __sdf_public_type_693 { return __sdf_public_in_693(value) }),
__sdf_field_716: append([]byte(nil), value.Bytes...),
}
}
func __sdf_public_out_690(value __sdf_public_type_690) __sdf_dependency_0.Location {
return __sdf_dependency_0.Location{
Source: __sdf_public_string(value.__sdf_field_712),
Start: value.__sdf_field_713,
End: value.__sdf_field_714,
Text: __sdf_public_out_maybe(value.__sdf_field_715, func(value __sdf_public_type_693) __sdf_dependency_0.TextRange { return __sdf_public_out_693(value) }),
Bytes: append([]byte(nil), value.__sdf_field_716...),
}
}

func __sdf_public_in_693(value __sdf_dependency_0.TextRange) __sdf_public_type_693 {
return __sdf_public_type_693{
__sdf_field_722: __sdf_public_in_691(value.Start),
__sdf_field_723: __sdf_public_in_691(value.End),
}
}
func __sdf_public_out_693(value __sdf_public_type_693) __sdf_dependency_0.TextRange {
return __sdf_dependency_0.TextRange{
Start: __sdf_public_out_691(value.__sdf_field_722),
End: __sdf_public_out_691(value.__sdf_field_723),
}
}

func __sdf_public_in_691(value __sdf_dependency_0.Position) __sdf_public_type_691 {
return __sdf_public_type_691{
__sdf_field_717: value.Offset,
__sdf_field_718: value.Line,
__sdf_field_719: value.Column,
}
}
func __sdf_public_out_691(value __sdf_public_type_691) __sdf_dependency_0.Position {
return __sdf_dependency_0.Position{
Offset: value.__sdf_field_717,
Line: value.__sdf_field_718,
Column: value.__sdf_field_719,
}
}


func __sdf_utf8_invalid_offset(value []byte) int {
    for offset := 0; offset < len(value); {
        scalar, width := utf8.DecodeRune(value[offset:])
        if scalar == utf8.RuneError && width == 1 { return offset }
        offset += width
    }
    return -1
}
func __sdf_public_fn_13(__sdf_p_11 []byte, __sdf_p_12 uint64) __sdf_outcome[string, __sdf_public_type_7] {
    var __sdf_utf8_byte_count = uint64(len(__sdf_p_11));
    _ = __sdf_utf8_byte_count;
    if (__sdf_utf8_byte_count > __sdf_p_12) {
    return __sdf_outcome[string, __sdf_public_type_7]{sdf_tag: 2, sdf_failure: __sdf_public_type_7{sdf_tag: 6, sdf_variant_5: __sdf_public_type_2{__sdf_field_0: __sdf_utf8_byte_count, __sdf_field_1: __sdf_p_12}}};
    }
    __sdf_utf8_at := __sdf_utf8_invalid_offset(__sdf_p_11);
    if (__sdf_utf8_at >= 0) {
    return __sdf_outcome[string, __sdf_public_type_7]{sdf_tag: 2, sdf_failure: __sdf_public_type_7{sdf_tag: 7, sdf_variant_6: __sdf_public_type_4{__sdf_field_3: uint64(__sdf_utf8_at)}}};
    }
    return __sdf_outcome[string, __sdf_public_type_7]{sdf_tag: 1, sdf_success: string(__sdf_p_11)};
  }
func __sdf_public_fn_16(__sdf_p_14 string, __sdf_p_15 uint64) __sdf_outcome[[]byte, __sdf_public_type_7] {
    if !utf8.ValidString(__sdf_p_14) { panic("Invalid UTF-8") };
    var __sdf_utf8_byte_count = uint64(len(__sdf_p_14));
    _ = __sdf_utf8_byte_count;
    if (__sdf_utf8_byte_count > __sdf_p_15) {
    return __sdf_outcome[[]byte, __sdf_public_type_7]{sdf_tag: 2, sdf_failure: __sdf_public_type_7{sdf_tag: 6, sdf_variant_5: __sdf_public_type_2{__sdf_field_0: __sdf_utf8_byte_count, __sdf_field_1: __sdf_p_15}}};
    }
    return __sdf_outcome[[]byte, __sdf_public_type_7]{sdf_tag: 1, sdf_success: []byte(__sdf_p_14)};
  }
func __sdf_public_fn_343(__sdf_p_18 *string, __sdf_p_19 *string) __sdf_outcome[[]byte, string] {
    if !utf8.ValidString((*__sdf_p_18)) { panic("Invalid UTF-8") };
    if !utf8.ValidString((*__sdf_p_19)) { panic("Invalid UTF-8") };
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_22 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_368(&(*__sdf_p_18));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_20 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_20;
{
    return __sdf_local_20;
}
}
case 2: {
    var __sdf_local_21 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_21;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_21)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_22;
    var __sdf_local_25 = (func() []byte {
    var __sdf_match_23 = __sdf_public_fn_368(&(*__sdf_p_19));
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var __sdf_local_23 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    _ = __sdf_local_23;
{
    return __sdf_local_23;
}
}
case 2: {
    var __sdf_local_24 = (__sdf_match_23).sdf_failure;
    _ = __sdf_local_24;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_24)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_25;
{
    return __sdf_outcome[[]byte, string]{sdf_tag: 1, sdf_success: __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_379 = (__sdf_local_22);
    _ = __sdf_local_379;
    var __sdf_local_380 = (__sdf_local_25);
    _ = __sdf_local_380;
    return [][]byte{__sdf_local_379, __sdf_local_380};
})()))};
}
    });
  }
func __sdf_public_fn_344(__sdf_p_26 *__sdf_public_type_690, __sdf_p_27 *[]__sdf_public_type_337) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_30 = (func() __sdf_public_type_340 {
    var __sdf_match_2 = __sdf_public_fn_377(&(*__sdf_p_26), &(*__sdf_p_27));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_28 = (__sdf_match_2).sdf_success;
    _ = __sdf_local_28;
{
    return __sdf_local_28;
}
}
case 2: {
    var __sdf_local_29 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_29;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_29)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_30;
    var __sdf_local_33 = (func() []byte {
    var __sdf_match_23 = __sdf_public_fn_343(__sdf_borrow_temporary(("  --> ")), __sdf_borrow_temporary(((__sdf_local_30).__sdf_field_341).__sdf_field_712));
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var __sdf_local_31 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    _ = __sdf_local_31;
{
    return __sdf_local_31;
}
}
case 2: {
    var __sdf_local_32 = (__sdf_match_23).sdf_failure;
    _ = __sdf_local_32;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_32)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_33;
    var __sdf_local_39 = (func() []byte {
    var __sdf_match_49 = (func() __sdf_maybe[__sdf_public_type_693] {
    var __sdf_local_382 = (func() __sdf_public_type_690 {
    var __sdf_local_381 = (__sdf_local_30);
    _ = __sdf_local_381;
    return (__sdf_local_381).__sdf_field_341;
})();
    _ = __sdf_local_382;
    return __sdf_maybe_copy_plain((__sdf_local_382).__sdf_field_715);
})();
    _ = __sdf_match_49;
switch ((__sdf_match_49).sdf_tag) {
case 1: {
    var __sdf_local_34 = (__sdf_match_49).sdf_payload;
    _ = __sdf_local_34;
    var __sdf_local_35 = ((func() __sdf_public_type_691 {
    var __sdf_local_383 = (__sdf_local_34);
    _ = __sdf_local_383;
    return (__sdf_local_383).__sdf_field_722;
})());
    _ = __sdf_local_35;
    return __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_384 = []byte{(byte(58))};
    _ = __sdf_local_384;
    var __sdf_local_385 = __sdf_public_fn_371(__sdf_borrow_temporary((__sdf_local_35).__sdf_field_718));
    _ = __sdf_local_385;
    var __sdf_local_386 = []byte{(byte(58))};
    _ = __sdf_local_386;
    var __sdf_local_387 = __sdf_public_fn_371(__sdf_borrow_temporary((__sdf_local_35).__sdf_field_719));
    _ = __sdf_local_387;
    return [][]byte{__sdf_local_384, __sdf_local_385, __sdf_local_386, __sdf_local_387};
})()));
}
case 0: {
    var __sdf_local_38 = (func() []byte {
    var __sdf_match_117 = __sdf_public_fn_368(__sdf_borrow_temporary((":bytes ")));
    _ = __sdf_match_117;
switch ((__sdf_match_117).sdf_tag) {
case 1: {
    var __sdf_local_36 = __sdf_bytes_copy((__sdf_match_117).sdf_success);
    _ = __sdf_local_36;
{
    return __sdf_local_36;
}
}
case 2: {
    var __sdf_local_37 = (__sdf_match_117).sdf_failure;
    _ = __sdf_local_37;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_37)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_38;
    return __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_388 = (__sdf_local_38);
    _ = __sdf_local_388;
    var __sdf_local_389 = __sdf_public_fn_371(__sdf_borrow_temporary(((__sdf_local_30).__sdf_field_341).__sdf_field_713));
    _ = __sdf_local_389;
    var __sdf_local_390 = []byte{(byte(46)), (byte(46))};
    _ = __sdf_local_390;
    var __sdf_local_391 = __sdf_public_fn_371(__sdf_borrow_temporary(((__sdf_local_30).__sdf_field_341).__sdf_field_714));
    _ = __sdf_local_391;
    return [][]byte{__sdf_local_388, __sdf_local_389, __sdf_local_390, __sdf_local_391};
})()));
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_39;
    var __sdf_local_41 = (func() []byte {
    var __sdf_match_175 = (func() __sdf_maybe[__sdf_public_type_690] {
    var __sdf_local_392 = (__sdf_local_30);
    _ = __sdf_local_392;
    return __sdf_maybe_copy_plain((__sdf_local_392).__sdf_field_342);
})();
    _ = __sdf_match_175;
switch ((__sdf_match_175).sdf_tag) {
case 1: {
    var __sdf_local_40 = (__sdf_match_175).sdf_payload;
    _ = __sdf_local_40;
    return __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_394 = []byte{(byte(10)), (byte(32)), (byte(32)), (byte(124)), (byte(32))};
    _ = __sdf_local_394;
    var __sdf_local_395 = (func() []byte {
    var __sdf_local_393 = (__sdf_local_40);
    _ = __sdf_local_393;
    return __sdf_bytes_copy((__sdf_local_393).__sdf_field_716);
})();
    _ = __sdf_local_395;
    return [][]byte{__sdf_local_394, __sdf_local_395};
})()));
}
case 0: {
    return []byte{};
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_41;
{
    return __sdf_outcome[[]byte, string]{sdf_tag: 1, sdf_success: __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_396 = (__sdf_local_33);
    _ = __sdf_local_396;
    var __sdf_local_397 = (__sdf_local_39);
    _ = __sdf_local_397;
    var __sdf_local_398 = (__sdf_local_41);
    _ = __sdf_local_398;
    return [][]byte{__sdf_local_396, __sdf_local_397, __sdf_local_398};
})()))};
}
    });
  }
func __sdf_public_fn_345(__sdf_p_42 *__sdf_public_type_327, __sdf_p_43 *[]__sdf_public_type_337) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_46 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_368(__sdf_borrow_temporary(((*__sdf_p_42)).__sdf_field_328));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_44 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_44;
{
    return __sdf_local_44;
}
}
case 2: {
    var __sdf_local_45 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_45;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_45)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_46;
    var __sdf_local_51 = (func() []byte {
    var __sdf_local_403 []byte;
    _ = &__sdf_local_403;
    {
    var __sdf_scoped_402 = __sdf_borrow_temporary(((*__sdf_p_42)).__sdf_field_329);
    _ = __sdf_scoped_402;
    __sdf_local_403 = (func() []byte {
    var __sdf_match_29 = (*__sdf_scoped_402);
    _ = __sdf_match_29;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    var __sdf_scoped_47 = &(__sdf_match_29).sdf_payload;
    _ = __sdf_scoped_47;
    var __sdf_local_50 = (func() []byte {
    var __sdf_match_33 = __sdf_public_fn_368(&(*__sdf_scoped_47));
    _ = __sdf_match_33;
switch ((__sdf_match_33).sdf_tag) {
case 1: {
    var __sdf_local_48 = __sdf_bytes_copy((__sdf_match_33).sdf_success);
    _ = __sdf_local_48;
{
    return __sdf_local_48;
}
}
case 2: {
    var __sdf_local_49 = (__sdf_match_33).sdf_failure;
    _ = __sdf_local_49;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_49)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_50;
    return __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_399 = []byte{(byte(91))};
    _ = __sdf_local_399;
    var __sdf_local_400 = (__sdf_local_50);
    _ = __sdf_local_400;
    var __sdf_local_401 = []byte{(byte(93))};
    _ = __sdf_local_401;
    return [][]byte{__sdf_local_399, __sdf_local_400, __sdf_local_401};
})()));
}
case 0: {
    return []byte{};
}
}
panic("invalid match tag");
})();
    }
    return __sdf_local_403;
})();
    _ = __sdf_local_51;
    var __sdf_local_54 = (func() []byte {
    var __sdf_match_86 = __sdf_public_fn_343(__sdf_borrow_temporary((": ")), __sdf_borrow_temporary((((*__sdf_p_42)).__sdf_field_330).__sdf_field_315));
    _ = __sdf_match_86;
switch ((__sdf_match_86).sdf_tag) {
case 1: {
    var __sdf_local_52 = __sdf_bytes_copy((__sdf_match_86).sdf_success);
    _ = __sdf_local_52;
{
    return __sdf_local_52;
}
}
case 2: {
    var __sdf_local_53 = (__sdf_match_86).sdf_failure;
    _ = __sdf_local_53;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_53)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_54;
    var __sdf_local_55 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_404 = (__sdf_local_46);
    _ = __sdf_local_404;
    var __sdf_local_405 = (__sdf_local_51);
    _ = __sdf_local_405;
    var __sdf_local_406 = (__sdf_local_54);
    _ = __sdf_local_406;
    return [][]byte{__sdf_local_404, __sdf_local_405, __sdf_local_406};
})()));
    _ = __sdf_local_55;
    _ = (func() struct{} {
    {
    var __sdf_scoped_461 = __sdf_borrow_temporary(((*__sdf_p_42)).__sdf_field_331);
    _ = __sdf_scoped_461;
    _ = (func() struct{} {
    var __sdf_match_145 = (*__sdf_scoped_461);
    _ = __sdf_match_145;
switch ((__sdf_match_145).sdf_tag) {
case 1: {
    var __sdf_scoped_56 = &(__sdf_match_145).sdf_payload;
    _ = __sdf_scoped_56;
    {
    var __sdf_local_59 = (func() []byte {
    var __sdf_match_151 = __sdf_public_fn_344(&(*__sdf_scoped_56), &(*__sdf_p_43));
    _ = __sdf_match_151;
switch ((__sdf_match_151).sdf_tag) {
case 1: {
    var __sdf_local_57 = __sdf_bytes_copy((__sdf_match_151).sdf_success);
    _ = __sdf_local_57;
{
    return __sdf_local_57;
}
}
case 2: {
    var __sdf_local_58 = (__sdf_match_151).sdf_failure;
    _ = __sdf_local_58;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_58)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_59;
    _ = (func() []byte {
    var __sdf_local_410 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_407 = (__sdf_local_55);
    _ = __sdf_local_407;
    var __sdf_local_408 = []byte{(byte(10))};
    _ = __sdf_local_408;
    var __sdf_local_409 = (__sdf_local_59);
    _ = __sdf_local_409;
    return [][]byte{__sdf_local_407, __sdf_local_408, __sdf_local_409};
})()));
    _ = __sdf_local_410;
    __sdf_local_55 = __sdf_local_410;
    return __sdf_local_55;
})();
    }
    for _, __sdf_each_60 := range (__sdf_seq_copy_plain(((*__sdf_p_42)).__sdf_field_332)) {
    var __sdf_local_60 = __sdf_each_60;
    _ = __sdf_local_60;
    var __sdf_local_63 = (func() []byte {
    var __sdf_match_217 = __sdf_public_fn_344(__sdf_borrow_temporary((__sdf_local_60).__sdf_field_319), &(*__sdf_p_43));
    _ = __sdf_match_217;
switch ((__sdf_match_217).sdf_tag) {
case 1: {
    var __sdf_local_61 = __sdf_bytes_copy((__sdf_match_217).sdf_success);
    _ = __sdf_local_61;
{
    return __sdf_local_61;
}
}
case 2: {
    var __sdf_local_62 = (__sdf_match_217).sdf_failure;
    _ = __sdf_local_62;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_62)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_63;
    _ = (func() []byte {
    var __sdf_local_415 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_412 = (__sdf_local_55);
    _ = __sdf_local_412;
    var __sdf_local_413 = []byte{(byte(10))};
    _ = __sdf_local_413;
    var __sdf_local_414 = (__sdf_local_63);
    _ = __sdf_local_414;
    return [][]byte{__sdf_local_412, __sdf_local_413, __sdf_local_414};
})()));
    _ = __sdf_local_415;
    __sdf_local_55 = __sdf_local_415;
    return __sdf_local_55;
})();
    _ = (func() struct{} {
    var __sdf_match_275 = (func() __sdf_maybe[__sdf_public_type_314] {
    var __sdf_local_416 = (__sdf_local_60);
    _ = __sdf_local_416;
    return __sdf_maybe_copy_plain((__sdf_local_416).__sdf_field_320);
})();
    _ = __sdf_match_275;
switch ((__sdf_match_275).sdf_tag) {
case 1: {
    var __sdf_local_64 = (__sdf_match_275).sdf_payload;
    _ = __sdf_local_64;
    {
    var __sdf_local_67 = (func() []byte {
    var __sdf_match_292 = __sdf_public_fn_343(__sdf_borrow_temporary(("\U0000000a  = ")), __sdf_borrow_temporary((__sdf_local_64).__sdf_field_315));
    _ = __sdf_match_292;
switch ((__sdf_match_292).sdf_tag) {
case 1: {
    var __sdf_local_65 = __sdf_bytes_copy((__sdf_match_292).sdf_success);
    _ = __sdf_local_65;
{
    return __sdf_local_65;
}
}
case 2: {
    var __sdf_local_66 = (__sdf_match_292).sdf_failure;
    _ = __sdf_local_66;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_66)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_67;
    _ = (func() []byte {
    var __sdf_local_419 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_417 = (__sdf_local_55);
    _ = __sdf_local_417;
    var __sdf_local_418 = (__sdf_local_67);
    _ = __sdf_local_418;
    return [][]byte{__sdf_local_417, __sdf_local_418};
})()));
    _ = __sdf_local_419;
    __sdf_local_55 = __sdf_local_419;
    return __sdf_local_55;
})();
    }
{
    return struct{}{};
}
}
case 0: {
    {
    }
{
    return struct{}{};
}
}
}
panic("invalid match tag");
})();
    }
    for _, __sdf_each_68 := range (__sdf_seq_copy_plain(((*__sdf_p_42)).__sdf_field_333)) {
    var __sdf_local_68 = __sdf_each_68;
    _ = __sdf_local_68;
    var __sdf_local_71 = (func() []byte {
    var __sdf_match_368 = __sdf_public_fn_343(__sdf_borrow_temporary(("\U0000000a  = note: ")), __sdf_borrow_temporary((__sdf_local_68).__sdf_field_315));
    _ = __sdf_match_368;
switch ((__sdf_match_368).sdf_tag) {
case 1: {
    var __sdf_local_69 = __sdf_bytes_copy((__sdf_match_368).sdf_success);
    _ = __sdf_local_69;
{
    return __sdf_local_69;
}
}
case 2: {
    var __sdf_local_70 = (__sdf_match_368).sdf_failure;
    _ = __sdf_local_70;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_70)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_71;
    _ = (func() []byte {
    var __sdf_local_423 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_421 = (__sdf_local_55);
    _ = __sdf_local_421;
    var __sdf_local_422 = (__sdf_local_71);
    _ = __sdf_local_422;
    return [][]byte{__sdf_local_421, __sdf_local_422};
})()));
    _ = __sdf_local_423;
    __sdf_local_55 = __sdf_local_423;
    return __sdf_local_55;
})();
    }
    for _, __sdf_each_72 := range (__sdf_seq_copy_plain(((*__sdf_p_42)).__sdf_field_334)) {
    var __sdf_local_72 = __sdf_each_72;
    _ = __sdf_local_72;
    var __sdf_local_75 = (func() []byte {
    var __sdf_match_431 = __sdf_public_fn_343(__sdf_borrow_temporary(("\U0000000a  = help: ")), __sdf_borrow_temporary(((__sdf_local_72).__sdf_field_325).__sdf_field_315));
    _ = __sdf_match_431;
switch ((__sdf_match_431).sdf_tag) {
case 1: {
    var __sdf_local_73 = __sdf_bytes_copy((__sdf_match_431).sdf_success);
    _ = __sdf_local_73;
{
    return __sdf_local_73;
}
}
case 2: {
    var __sdf_local_74 = (__sdf_match_431).sdf_failure;
    _ = __sdf_local_74;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_74)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_75;
    _ = (func() []byte {
    var __sdf_local_427 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_425 = (__sdf_local_55);
    _ = __sdf_local_425;
    var __sdf_local_426 = (__sdf_local_75);
    _ = __sdf_local_426;
    return [][]byte{__sdf_local_425, __sdf_local_426};
})()));
    _ = __sdf_local_427;
    __sdf_local_55 = __sdf_local_427;
    return __sdf_local_55;
})();
    for _, __sdf_each_76 := range (func() []__sdf_public_type_321 {
    var __sdf_local_428 = (__sdf_local_72);
    _ = __sdf_local_428;
    return __sdf_seq_copy_plain((__sdf_local_428).__sdf_field_326);
})() {
    var __sdf_local_76 = __sdf_each_76;
    _ = __sdf_local_76;
    var __sdf_local_79 = (func() []byte {
    var __sdf_match_500 = __sdf_public_fn_344(__sdf_borrow_temporary((__sdf_local_76).__sdf_field_322), &(*__sdf_p_43));
    _ = __sdf_match_500;
switch ((__sdf_match_500).sdf_tag) {
case 1: {
    var __sdf_local_77 = __sdf_bytes_copy((__sdf_match_500).sdf_success);
    _ = __sdf_local_77;
{
    return __sdf_local_77;
}
}
case 2: {
    var __sdf_local_78 = (__sdf_match_500).sdf_failure;
    _ = __sdf_local_78;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_78)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_79;
    var __sdf_local_82 = (func() []byte {
    var __sdf_match_521 = __sdf_public_fn_373(__sdf_borrow_temporary((__sdf_local_76).__sdf_field_323));
    _ = __sdf_match_521;
switch ((__sdf_match_521).sdf_tag) {
case 1: {
    var __sdf_local_80 = __sdf_bytes_copy((__sdf_match_521).sdf_success);
    _ = __sdf_local_80;
{
    return __sdf_local_80;
}
}
case 2: {
    var __sdf_local_81 = (__sdf_match_521).sdf_failure;
    _ = __sdf_local_81;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_81)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_82;
    var __sdf_local_85 = (func() []byte {
    var __sdf_match_542 = __sdf_public_fn_368(__sdf_borrow_temporary(("\U0000000a  = replacement: ")));
    _ = __sdf_match_542;
switch ((__sdf_match_542).sdf_tag) {
case 1: {
    var __sdf_local_83 = __sdf_bytes_copy((__sdf_match_542).sdf_success);
    _ = __sdf_local_83;
{
    return __sdf_local_83;
}
}
case 2: {
    var __sdf_local_84 = (__sdf_match_542).sdf_failure;
    _ = __sdf_local_84;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_84)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_85;
    _ = (func() []byte {
    var __sdf_local_435 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_430 = (__sdf_local_55);
    _ = __sdf_local_430;
    var __sdf_local_431 = []byte{(byte(10))};
    _ = __sdf_local_431;
    var __sdf_local_432 = (__sdf_local_79);
    _ = __sdf_local_432;
    var __sdf_local_433 = (__sdf_local_85);
    _ = __sdf_local_433;
    var __sdf_local_434 = (__sdf_local_82);
    _ = __sdf_local_434;
    return [][]byte{__sdf_local_430, __sdf_local_431, __sdf_local_432, __sdf_local_433, __sdf_local_434};
})()));
    _ = __sdf_local_435;
    __sdf_local_55 = __sdf_local_435;
    return __sdf_local_55;
})();
    }
    }
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 1, sdf_success: (__sdf_local_55)}});
}
}
case 0: {
    {
    }
    for _, __sdf_each_86 := range (__sdf_seq_copy_plain(((*__sdf_p_42)).__sdf_field_332)) {
    var __sdf_local_86 = __sdf_each_86;
    _ = __sdf_local_86;
    var __sdf_local_89 = (func() []byte {
    var __sdf_match_641 = __sdf_public_fn_344(__sdf_borrow_temporary((__sdf_local_86).__sdf_field_319), &(*__sdf_p_43));
    _ = __sdf_match_641;
switch ((__sdf_match_641).sdf_tag) {
case 1: {
    var __sdf_local_87 = __sdf_bytes_copy((__sdf_match_641).sdf_success);
    _ = __sdf_local_87;
{
    return __sdf_local_87;
}
}
case 2: {
    var __sdf_local_88 = (__sdf_match_641).sdf_failure;
    _ = __sdf_local_88;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_88)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_89;
    _ = (func() []byte {
    var __sdf_local_440 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_437 = (__sdf_local_55);
    _ = __sdf_local_437;
    var __sdf_local_438 = []byte{(byte(10))};
    _ = __sdf_local_438;
    var __sdf_local_439 = (__sdf_local_89);
    _ = __sdf_local_439;
    return [][]byte{__sdf_local_437, __sdf_local_438, __sdf_local_439};
})()));
    _ = __sdf_local_440;
    __sdf_local_55 = __sdf_local_440;
    return __sdf_local_55;
})();
    _ = (func() struct{} {
    var __sdf_match_699 = (func() __sdf_maybe[__sdf_public_type_314] {
    var __sdf_local_441 = (__sdf_local_86);
    _ = __sdf_local_441;
    return __sdf_maybe_copy_plain((__sdf_local_441).__sdf_field_320);
})();
    _ = __sdf_match_699;
switch ((__sdf_match_699).sdf_tag) {
case 1: {
    var __sdf_local_90 = (__sdf_match_699).sdf_payload;
    _ = __sdf_local_90;
    {
    var __sdf_local_93 = (func() []byte {
    var __sdf_match_716 = __sdf_public_fn_343(__sdf_borrow_temporary(("\U0000000a  = ")), __sdf_borrow_temporary((__sdf_local_90).__sdf_field_315));
    _ = __sdf_match_716;
switch ((__sdf_match_716).sdf_tag) {
case 1: {
    var __sdf_local_91 = __sdf_bytes_copy((__sdf_match_716).sdf_success);
    _ = __sdf_local_91;
{
    return __sdf_local_91;
}
}
case 2: {
    var __sdf_local_92 = (__sdf_match_716).sdf_failure;
    _ = __sdf_local_92;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_92)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_93;
    _ = (func() []byte {
    var __sdf_local_444 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_442 = (__sdf_local_55);
    _ = __sdf_local_442;
    var __sdf_local_443 = (__sdf_local_93);
    _ = __sdf_local_443;
    return [][]byte{__sdf_local_442, __sdf_local_443};
})()));
    _ = __sdf_local_444;
    __sdf_local_55 = __sdf_local_444;
    return __sdf_local_55;
})();
    }
{
    return struct{}{};
}
}
case 0: {
    {
    }
{
    return struct{}{};
}
}
}
panic("invalid match tag");
})();
    }
    for _, __sdf_each_94 := range (__sdf_seq_copy_plain(((*__sdf_p_42)).__sdf_field_333)) {
    var __sdf_local_94 = __sdf_each_94;
    _ = __sdf_local_94;
    var __sdf_local_97 = (func() []byte {
    var __sdf_match_792 = __sdf_public_fn_343(__sdf_borrow_temporary(("\U0000000a  = note: ")), __sdf_borrow_temporary((__sdf_local_94).__sdf_field_315));
    _ = __sdf_match_792;
switch ((__sdf_match_792).sdf_tag) {
case 1: {
    var __sdf_local_95 = __sdf_bytes_copy((__sdf_match_792).sdf_success);
    _ = __sdf_local_95;
{
    return __sdf_local_95;
}
}
case 2: {
    var __sdf_local_96 = (__sdf_match_792).sdf_failure;
    _ = __sdf_local_96;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_96)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_97;
    _ = (func() []byte {
    var __sdf_local_448 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_446 = (__sdf_local_55);
    _ = __sdf_local_446;
    var __sdf_local_447 = (__sdf_local_97);
    _ = __sdf_local_447;
    return [][]byte{__sdf_local_446, __sdf_local_447};
})()));
    _ = __sdf_local_448;
    __sdf_local_55 = __sdf_local_448;
    return __sdf_local_55;
})();
    }
    for _, __sdf_each_98 := range (__sdf_seq_copy_plain(((*__sdf_p_42)).__sdf_field_334)) {
    var __sdf_local_98 = __sdf_each_98;
    _ = __sdf_local_98;
    var __sdf_local_101 = (func() []byte {
    var __sdf_match_855 = __sdf_public_fn_343(__sdf_borrow_temporary(("\U0000000a  = help: ")), __sdf_borrow_temporary(((__sdf_local_98).__sdf_field_325).__sdf_field_315));
    _ = __sdf_match_855;
switch ((__sdf_match_855).sdf_tag) {
case 1: {
    var __sdf_local_99 = __sdf_bytes_copy((__sdf_match_855).sdf_success);
    _ = __sdf_local_99;
{
    return __sdf_local_99;
}
}
case 2: {
    var __sdf_local_100 = (__sdf_match_855).sdf_failure;
    _ = __sdf_local_100;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_100)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_101;
    _ = (func() []byte {
    var __sdf_local_452 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_450 = (__sdf_local_55);
    _ = __sdf_local_450;
    var __sdf_local_451 = (__sdf_local_101);
    _ = __sdf_local_451;
    return [][]byte{__sdf_local_450, __sdf_local_451};
})()));
    _ = __sdf_local_452;
    __sdf_local_55 = __sdf_local_452;
    return __sdf_local_55;
})();
    for _, __sdf_each_102 := range (func() []__sdf_public_type_321 {
    var __sdf_local_453 = (__sdf_local_98);
    _ = __sdf_local_453;
    return __sdf_seq_copy_plain((__sdf_local_453).__sdf_field_326);
})() {
    var __sdf_local_102 = __sdf_each_102;
    _ = __sdf_local_102;
    var __sdf_local_105 = (func() []byte {
    var __sdf_match_924 = __sdf_public_fn_344(__sdf_borrow_temporary((__sdf_local_102).__sdf_field_322), &(*__sdf_p_43));
    _ = __sdf_match_924;
switch ((__sdf_match_924).sdf_tag) {
case 1: {
    var __sdf_local_103 = __sdf_bytes_copy((__sdf_match_924).sdf_success);
    _ = __sdf_local_103;
{
    return __sdf_local_103;
}
}
case 2: {
    var __sdf_local_104 = (__sdf_match_924).sdf_failure;
    _ = __sdf_local_104;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_104)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_105;
    var __sdf_local_108 = (func() []byte {
    var __sdf_match_945 = __sdf_public_fn_373(__sdf_borrow_temporary((__sdf_local_102).__sdf_field_323));
    _ = __sdf_match_945;
switch ((__sdf_match_945).sdf_tag) {
case 1: {
    var __sdf_local_106 = __sdf_bytes_copy((__sdf_match_945).sdf_success);
    _ = __sdf_local_106;
{
    return __sdf_local_106;
}
}
case 2: {
    var __sdf_local_107 = (__sdf_match_945).sdf_failure;
    _ = __sdf_local_107;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_107)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_108;
    var __sdf_local_111 = (func() []byte {
    var __sdf_match_966 = __sdf_public_fn_368(__sdf_borrow_temporary(("\U0000000a  = replacement: ")));
    _ = __sdf_match_966;
switch ((__sdf_match_966).sdf_tag) {
case 1: {
    var __sdf_local_109 = __sdf_bytes_copy((__sdf_match_966).sdf_success);
    _ = __sdf_local_109;
{
    return __sdf_local_109;
}
}
case 2: {
    var __sdf_local_110 = (__sdf_match_966).sdf_failure;
    _ = __sdf_local_110;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_110)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_111;
    _ = (func() []byte {
    var __sdf_local_460 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_455 = (__sdf_local_55);
    _ = __sdf_local_455;
    var __sdf_local_456 = []byte{(byte(10))};
    _ = __sdf_local_456;
    var __sdf_local_457 = (__sdf_local_105);
    _ = __sdf_local_457;
    var __sdf_local_458 = (__sdf_local_111);
    _ = __sdf_local_458;
    var __sdf_local_459 = (__sdf_local_108);
    _ = __sdf_local_459;
    return [][]byte{__sdf_local_455, __sdf_local_456, __sdf_local_457, __sdf_local_458, __sdf_local_459};
})()));
    _ = __sdf_local_460;
    __sdf_local_55 = __sdf_local_460;
    return __sdf_local_55;
})();
    }
    }
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 1, sdf_success: (__sdf_local_55)}});
}
}
}
panic("invalid match tag");
})();
    panic("unreachable transfer");
    }
})();
    panic("unreachable transfer");
    });
  }
func __sdf_public_fn_346(__sdf_p_112 *__sdf_public_type_335, __sdf_p_113 *[]__sdf_public_type_337) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_114 = []byte{};
    _ = __sdf_local_114;
    var __sdf_local_115 = (true);
    _ = __sdf_local_115;
    for _, __sdf_each_116 := range (__sdf_seq_copy_plain(((*__sdf_p_112)).__sdf_field_336)) {
    var __sdf_local_116 = __sdf_each_116;
    _ = __sdf_local_116;
    var __sdf_local_119 = (func() []byte {
    var __sdf_match_18 = __sdf_public_fn_345(&__sdf_local_116, &(*__sdf_p_113));
    _ = __sdf_match_18;
switch ((__sdf_match_18).sdf_tag) {
case 1: {
    var __sdf_local_117 = __sdf_bytes_copy((__sdf_match_18).sdf_success);
    _ = __sdf_local_117;
{
    return __sdf_local_117;
}
}
case 2: {
    var __sdf_local_118 = (__sdf_match_18).sdf_failure;
    _ = __sdf_local_118;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_118)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_119;
    _ = (func() []byte {
    var __sdf_local_466 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_463 = (__sdf_local_114);
    _ = __sdf_local_463;
    var __sdf_local_464 = ((func() []byte {
if ((__sdf_local_115)) {
    return []byte{};
} else {
    return []byte{(byte(10))};
}
})());
    _ = __sdf_local_464;
    var __sdf_local_465 = (__sdf_local_119);
    _ = __sdf_local_465;
    return [][]byte{__sdf_local_463, __sdf_local_464, __sdf_local_465};
})()));
    _ = __sdf_local_466;
    __sdf_local_114 = __sdf_local_466;
    return __sdf_local_114;
})();
    _ = (func() bool {
    var __sdf_local_467 = (false);
    _ = __sdf_local_467;
    __sdf_local_115 = __sdf_local_467;
    return __sdf_local_115;
})();
    }
{
    return __sdf_outcome[[]byte, string]{sdf_tag: 1, sdf_success: (__sdf_local_114)};
}
    });
  }
func __sdf_public_fn_347() []byte {
    return []byte{(byte(110)), (byte(117)), (byte(108)), (byte(108))};
  }
func __sdf_public_fn_348(__sdf_p_120 *[][]byte) []byte {
    var __sdf_local_121 = []byte{(byte(91))};
    _ = __sdf_local_121;
    var __sdf_local_122 = (true);
    _ = __sdf_local_122;
    for _, __sdf_each_123 := range (__sdf_seq_copy((*__sdf_p_120), __sdf_bytes_copy)) {
    var __sdf_local_123 = __sdf_bytes_copy(__sdf_each_123);
    _ = __sdf_local_123;
    _ = (func() []byte {
    var __sdf_local_472 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_469 = (__sdf_local_121);
    _ = __sdf_local_469;
    var __sdf_local_470 = ((func() []byte {
if ((__sdf_local_122)) {
    return []byte{};
} else {
    return []byte{(byte(44))};
}
})());
    _ = __sdf_local_470;
    var __sdf_local_471 = (__sdf_local_123);
    _ = __sdf_local_471;
    return [][]byte{__sdf_local_469, __sdf_local_470, __sdf_local_471};
})()));
    _ = __sdf_local_472;
    __sdf_local_121 = __sdf_local_472;
    return __sdf_local_121;
})();
    _ = (func() bool {
    var __sdf_local_473 = (false);
    _ = __sdf_local_473;
    __sdf_local_122 = __sdf_local_473;
    return __sdf_local_122;
})();
    }
    return __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_474 = (__sdf_local_121);
    _ = __sdf_local_474;
    var __sdf_local_475 = []byte{(byte(93))};
    _ = __sdf_local_475;
    return [][]byte{__sdf_local_474, __sdf_local_475};
})()));
  }
func __sdf_public_fn_349(__sdf_p_124 *[]string, __sdf_p_125 *[][]byte) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_126 = []byte{(byte(123))};
    _ = __sdf_local_126;
    {
    var __sdf_local_127 = (uint64(0));
    _ = __sdf_local_127;
    for (func() bool {
    var __sdf_local_477 = (__sdf_local_127);
    _ = __sdf_local_477;
    var __sdf_local_478 = (__sdf_seq_len((*__sdf_p_124)));
    _ = __sdf_local_478;
    return (__sdf_local_477 < __sdf_local_478);
})() {
    var __sdf_local_130 = (func() []byte {
    var __sdf_match_36 = (func() __sdf_outcome[[]byte, string] {
    var __sdf_arg_37_0_0 = __sdf_integer_convert[uint64]((__sdf_local_127));
    _ = __sdf_arg_37_0_0;
    _ = __sdf_borrow_temporary((*__sdf_project_index((*__sdf_p_124), __sdf_arg_37_0_0)));
    return __sdf_public_fn_373(__sdf_borrow_temporary((*__sdf_project_index((*__sdf_p_124), __sdf_arg_37_0_0))));
})();
    _ = __sdf_match_36;
switch ((__sdf_match_36).sdf_tag) {
case 1: {
    var __sdf_local_128 = __sdf_bytes_copy((__sdf_match_36).sdf_success);
    _ = __sdf_local_128;
{
    return __sdf_local_128;
}
}
case 2: {
    var __sdf_local_129 = (__sdf_match_36).sdf_failure;
    _ = __sdf_local_129;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_129)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_130;
    _ = (func() []byte {
    var __sdf_local_488 = __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_483 = (__sdf_local_126);
    _ = __sdf_local_483;
    var __sdf_local_484 = ((func() []byte {
if ((func() bool {
    var __sdf_local_479 = (__sdf_local_127);
    _ = __sdf_local_479;
    var __sdf_local_480 = __sdf_integer_convert[uint64]((int32(0)));
    _ = __sdf_local_480;
    return (__sdf_local_479 == __sdf_local_480);
})()) {
    return []byte{};
} else {
    return []byte{(byte(44))};
}
})());
    _ = __sdf_local_484;
    var __sdf_local_485 = (__sdf_local_130);
    _ = __sdf_local_485;
    var __sdf_local_486 = []byte{(byte(58))};
    _ = __sdf_local_486;
    var __sdf_local_487 = (func() []byte {
    var __sdf_local_481 = (__sdf_seq_copy((*__sdf_p_125), __sdf_bytes_copy));
    _ = __sdf_local_481;
    var __sdf_local_482 = (__sdf_local_127);
    _ = __sdf_local_482;
    return __sdf_bytes_copy(__sdf_seq_read(__sdf_local_481, __sdf_local_482));
})();
    _ = __sdf_local_487;
    return [][]byte{__sdf_local_483, __sdf_local_484, __sdf_local_485, __sdf_local_486, __sdf_local_487};
})()));
    _ = __sdf_local_488;
    __sdf_local_126 = __sdf_local_488;
    return __sdf_local_126;
})();
    __sdf_local_127 = __sdf_integer_op(__sdf_local_127, uint64(1), '+');
    }
    }
{
    return __sdf_outcome[[]byte, string]{sdf_tag: 1, sdf_success: __sdf_public_fn_370(__sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_489 = (__sdf_local_126);
    _ = __sdf_local_489;
    var __sdf_local_490 = []byte{(byte(125))};
    _ = __sdf_local_490;
    return [][]byte{__sdf_local_489, __sdf_local_490};
})()))};
}
    });
  }
func __sdf_public_fn_350(__sdf_p_131 *__sdf_public_type_691) __sdf_outcome[[]byte, string] {
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_491 = ("offset");
    _ = __sdf_local_491;
    var __sdf_local_492 = ("line");
    _ = __sdf_local_492;
    var __sdf_local_493 = ("column");
    _ = __sdf_local_493;
    return []string{__sdf_local_491, __sdf_local_492, __sdf_local_493};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_494 = __sdf_public_fn_371(__sdf_borrow_temporary(((*__sdf_p_131)).__sdf_field_717));
    _ = __sdf_local_494;
    var __sdf_local_495 = __sdf_public_fn_371(__sdf_borrow_temporary(((*__sdf_p_131)).__sdf_field_718));
    _ = __sdf_local_495;
    var __sdf_local_496 = __sdf_public_fn_371(__sdf_borrow_temporary(((*__sdf_p_131)).__sdf_field_719));
    _ = __sdf_local_496;
    return [][]byte{__sdf_local_494, __sdf_local_495, __sdf_local_496};
})()));
  }
func __sdf_public_fn_351(__sdf_p_132 *__sdf_public_type_693) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_135 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_350(__sdf_borrow_temporary(((*__sdf_p_132)).__sdf_field_722));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_133 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_133;
{
    return __sdf_local_133;
}
}
case 2: {
    var __sdf_local_134 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_134;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_134)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_135;
    var __sdf_local_138 = (func() []byte {
    var __sdf_match_23 = __sdf_public_fn_350(__sdf_borrow_temporary(((*__sdf_p_132)).__sdf_field_723));
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var __sdf_local_136 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    _ = __sdf_local_136;
{
    return __sdf_local_136;
}
}
case 2: {
    var __sdf_local_137 = (__sdf_match_23).sdf_failure;
    _ = __sdf_local_137;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_137)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_138;
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_497 = ("start");
    _ = __sdf_local_497;
    var __sdf_local_498 = ("end");
    _ = __sdf_local_498;
    return []string{__sdf_local_497, __sdf_local_498};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_499 = (__sdf_local_135);
    _ = __sdf_local_499;
    var __sdf_local_500 = (__sdf_local_138);
    _ = __sdf_local_500;
    return [][]byte{__sdf_local_499, __sdf_local_500};
})()));
    });
  }
func __sdf_public_fn_352(__sdf_p_139 *__sdf_public_type_690, __sdf_p_140 *[]__sdf_public_type_337) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_143 = (func() __sdf_public_type_340 {
    var __sdf_match_2 = __sdf_public_fn_377(&(*__sdf_p_139), &(*__sdf_p_140));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_141 = (__sdf_match_2).sdf_success;
    _ = __sdf_local_141;
{
    return __sdf_local_141;
}
}
case 2: {
    var __sdf_local_142 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_142;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_142)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_143;
    var __sdf_local_146 = (func() []byte {
    var __sdf_match_23 = __sdf_public_fn_373(__sdf_borrow_temporary(((__sdf_local_143).__sdf_field_341).__sdf_field_712));
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var __sdf_local_144 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    _ = __sdf_local_144;
{
    return __sdf_local_144;
}
}
case 2: {
    var __sdf_local_145 = (__sdf_match_23).sdf_failure;
    _ = __sdf_local_145;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_145)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_146;
    var __sdf_local_150 = (func() []byte {
    var __sdf_match_44 = (func() __sdf_maybe[__sdf_public_type_693] {
    var __sdf_local_502 = (func() __sdf_public_type_690 {
    var __sdf_local_501 = (__sdf_local_143);
    _ = __sdf_local_501;
    return (__sdf_local_501).__sdf_field_341;
})();
    _ = __sdf_local_502;
    return __sdf_maybe_copy_plain((__sdf_local_502).__sdf_field_715);
})();
    _ = __sdf_match_44;
switch ((__sdf_match_44).sdf_tag) {
case 1: {
    var __sdf_local_147 = (__sdf_match_44).sdf_payload;
    _ = __sdf_local_147;
    var __sdf_match_65 = __sdf_public_fn_351(&__sdf_local_147);
    _ = __sdf_match_65;
switch ((__sdf_match_65).sdf_tag) {
case 1: {
    var __sdf_local_148 = __sdf_bytes_copy((__sdf_match_65).sdf_success);
    _ = __sdf_local_148;
{
    return __sdf_local_148;
}
}
case 2: {
    var __sdf_local_149 = (__sdf_match_65).sdf_failure;
    _ = __sdf_local_149;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_149)}});
}
}
}
panic("invalid match tag");
}
case 0: {
{
    return __sdf_public_fn_347();
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_150;
    var __sdf_local_157 = (func() []byte {
    var __sdf_match_92 = (func() __sdf_maybe[__sdf_public_type_690] {
    var __sdf_local_503 = (__sdf_local_143);
    _ = __sdf_local_503;
    return __sdf_maybe_copy_plain((__sdf_local_503).__sdf_field_342);
})();
    _ = __sdf_match_92;
switch ((__sdf_match_92).sdf_tag) {
case 1: {
    var __sdf_local_151 = (__sdf_match_92).sdf_payload;
    _ = __sdf_local_151;
    var __sdf_local_154 = (func() string {
    var __sdf_match_107 = __sdf_public_fn_369(__sdf_borrow_temporary((__sdf_local_151).__sdf_field_716));
    _ = __sdf_match_107;
switch ((__sdf_match_107).sdf_tag) {
case 1: {
    var __sdf_local_152 = (__sdf_match_107).sdf_success;
    _ = __sdf_local_152;
{
    return __sdf_local_152;
}
}
case 2: {
    var __sdf_local_153 = (__sdf_match_107).sdf_failure;
    _ = __sdf_local_153;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_153)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_154;
    var __sdf_match_127 = __sdf_public_fn_373(&__sdf_local_154);
    _ = __sdf_match_127;
switch ((__sdf_match_127).sdf_tag) {
case 1: {
    var __sdf_local_155 = __sdf_bytes_copy((__sdf_match_127).sdf_success);
    _ = __sdf_local_155;
{
    return __sdf_local_155;
}
}
case 2: {
    var __sdf_local_156 = (__sdf_match_127).sdf_failure;
    _ = __sdf_local_156;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_156)}});
}
}
}
panic("invalid match tag");
}
case 0: {
{
    return __sdf_public_fn_347();
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_157;
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_504 = ("source");
    _ = __sdf_local_504;
    var __sdf_local_505 = ("start");
    _ = __sdf_local_505;
    var __sdf_local_506 = ("end");
    _ = __sdf_local_506;
    var __sdf_local_507 = ("text");
    _ = __sdf_local_507;
    var __sdf_local_508 = ("source_line");
    _ = __sdf_local_508;
    return []string{__sdf_local_504, __sdf_local_505, __sdf_local_506, __sdf_local_507, __sdf_local_508};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_509 = (__sdf_local_146);
    _ = __sdf_local_509;
    var __sdf_local_510 = __sdf_public_fn_371(__sdf_borrow_temporary(((__sdf_local_143).__sdf_field_341).__sdf_field_713));
    _ = __sdf_local_510;
    var __sdf_local_511 = __sdf_public_fn_371(__sdf_borrow_temporary(((__sdf_local_143).__sdf_field_341).__sdf_field_714));
    _ = __sdf_local_511;
    var __sdf_local_512 = (__sdf_local_150);
    _ = __sdf_local_512;
    var __sdf_local_513 = (__sdf_local_157);
    _ = __sdf_local_513;
    return [][]byte{__sdf_local_509, __sdf_local_510, __sdf_local_511, __sdf_local_512, __sdf_local_513};
})()));
    });
  }
func __sdf_public_fn_353(__sdf_p_158 *__sdf_public_type_311) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_161 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_373(__sdf_borrow_temporary(((*__sdf_p_158)).__sdf_field_312));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_159 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_159;
{
    return __sdf_local_159;
}
}
case 2: {
    var __sdf_local_160 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_160;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_160)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_161;
    var __sdf_local_164 = (func() []byte {
    var __sdf_match_23 = __sdf_public_fn_373(__sdf_borrow_temporary(((*__sdf_p_158)).__sdf_field_313));
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var __sdf_local_162 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    _ = __sdf_local_162;
{
    return __sdf_local_162;
}
}
case 2: {
    var __sdf_local_163 = (__sdf_match_23).sdf_failure;
    _ = __sdf_local_163;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_163)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_164;
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_514 = ("name");
    _ = __sdf_local_514;
    var __sdf_local_515 = ("value");
    _ = __sdf_local_515;
    return []string{__sdf_local_514, __sdf_local_515};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_516 = (__sdf_local_161);
    _ = __sdf_local_516;
    var __sdf_local_517 = (__sdf_local_164);
    _ = __sdf_local_517;
    return [][]byte{__sdf_local_516, __sdf_local_517};
})()));
    });
  }
func __sdf_public_fn_354(__sdf_p_165 *__sdf_public_type_314) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_168 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_373(__sdf_borrow_temporary(((*__sdf_p_165)).__sdf_field_315));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_166 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_166;
{
    return __sdf_local_166;
}
}
case 2: {
    var __sdf_local_167 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_167;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_167)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_168;
    var __sdf_local_172 = (func() []byte {
    var __sdf_local_519 []byte;
    _ = &__sdf_local_519;
    {
    var __sdf_scoped_518 = __sdf_borrow_temporary(((*__sdf_p_165)).__sdf_field_316);
    _ = __sdf_scoped_518;
    __sdf_local_519 = (func() []byte {
    var __sdf_match_29 = (*__sdf_scoped_518);
    _ = __sdf_match_29;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    var __sdf_scoped_169 = &(__sdf_match_29).sdf_payload;
    _ = __sdf_scoped_169;
    var __sdf_match_32 = __sdf_public_fn_373(&(*__sdf_scoped_169));
    _ = __sdf_match_32;
switch ((__sdf_match_32).sdf_tag) {
case 1: {
    var __sdf_local_170 = __sdf_bytes_copy((__sdf_match_32).sdf_success);
    _ = __sdf_local_170;
{
    return __sdf_local_170;
}
}
case 2: {
    var __sdf_local_171 = (__sdf_match_32).sdf_failure;
    _ = __sdf_local_171;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_171)}});
}
}
}
panic("invalid match tag");
}
case 0: {
{
    return __sdf_public_fn_347();
}
}
}
panic("invalid match tag");
})();
    }
    return __sdf_local_519;
})();
    _ = __sdf_local_172;
    var __sdf_local_176 = (__sdf_seq_generate((func() uint64 {
    var __sdf_local_520 = (__sdf_seq_copy_plain(((*__sdf_p_165)).__sdf_field_317));
    _ = __sdf_local_520;
    return __sdf_seq_len(__sdf_local_520);
})(), func(__sdf_local_173 uint64) []byte {
    var __sdf_match_79 = (func() __sdf_outcome[[]byte, string] {
    var __sdf_arg_80_0_0 = __sdf_integer_convert[uint64]((__sdf_local_173));
    _ = __sdf_arg_80_0_0;
    _ = __sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_165)).__sdf_field_317, __sdf_arg_80_0_0)));
    return __sdf_public_fn_353(__sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_165)).__sdf_field_317, __sdf_arg_80_0_0))));
})();
    _ = __sdf_match_79;
switch ((__sdf_match_79).sdf_tag) {
case 1: {
    var __sdf_local_174 = __sdf_bytes_copy((__sdf_match_79).sdf_success);
    _ = __sdf_local_174;
{
    return __sdf_local_174;
}
}
case 2: {
    var __sdf_local_175 = (__sdf_match_79).sdf_failure;
    _ = __sdf_local_175;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_175)}});
}
}
}
panic("invalid match tag");
}));
    _ = __sdf_local_176;
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_521 = ("fallback");
    _ = __sdf_local_521;
    var __sdf_local_522 = ("key");
    _ = __sdf_local_522;
    var __sdf_local_523 = ("arguments");
    _ = __sdf_local_523;
    return []string{__sdf_local_521, __sdf_local_522, __sdf_local_523};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_524 = (__sdf_local_168);
    _ = __sdf_local_524;
    var __sdf_local_525 = (__sdf_local_172);
    _ = __sdf_local_525;
    var __sdf_local_526 = __sdf_public_fn_348(&__sdf_local_176);
    _ = __sdf_local_526;
    return [][]byte{__sdf_local_524, __sdf_local_525, __sdf_local_526};
})()));
    });
  }
func __sdf_public_fn_355(__sdf_p_177 *__sdf_public_type_318, __sdf_p_178 *[]__sdf_public_type_337) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_181 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_352(__sdf_borrow_temporary(((*__sdf_p_177)).__sdf_field_319), &(*__sdf_p_178));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_179 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_179;
{
    return __sdf_local_179;
}
}
case 2: {
    var __sdf_local_180 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_180;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_180)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_181;
    var __sdf_local_185 = (func() []byte {
    var __sdf_local_528 []byte;
    _ = &__sdf_local_528;
    {
    var __sdf_scoped_527 = __sdf_borrow_temporary(((*__sdf_p_177)).__sdf_field_320);
    _ = __sdf_scoped_527;
    __sdf_local_528 = (func() []byte {
    var __sdf_match_29 = (*__sdf_scoped_527);
    _ = __sdf_match_29;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    var __sdf_scoped_182 = &(__sdf_match_29).sdf_payload;
    _ = __sdf_scoped_182;
    var __sdf_match_32 = __sdf_public_fn_354(&(*__sdf_scoped_182));
    _ = __sdf_match_32;
switch ((__sdf_match_32).sdf_tag) {
case 1: {
    var __sdf_local_183 = __sdf_bytes_copy((__sdf_match_32).sdf_success);
    _ = __sdf_local_183;
{
    return __sdf_local_183;
}
}
case 2: {
    var __sdf_local_184 = (__sdf_match_32).sdf_failure;
    _ = __sdf_local_184;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_184)}});
}
}
}
panic("invalid match tag");
}
case 0: {
{
    return __sdf_public_fn_347();
}
}
}
panic("invalid match tag");
})();
    }
    return __sdf_local_528;
})();
    _ = __sdf_local_185;
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_529 = ("location");
    _ = __sdf_local_529;
    var __sdf_local_530 = ("message");
    _ = __sdf_local_530;
    return []string{__sdf_local_529, __sdf_local_530};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_531 = (__sdf_local_181);
    _ = __sdf_local_531;
    var __sdf_local_532 = (__sdf_local_185);
    _ = __sdf_local_532;
    return [][]byte{__sdf_local_531, __sdf_local_532};
})()));
    });
  }
func __sdf_public_fn_356(__sdf_p_186 *__sdf_public_type_321, __sdf_p_187 *[]__sdf_public_type_337) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_190 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_352(__sdf_borrow_temporary(((*__sdf_p_186)).__sdf_field_322), &(*__sdf_p_187));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_188 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_188;
{
    return __sdf_local_188;
}
}
case 2: {
    var __sdf_local_189 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_189;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_189)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_190;
    var __sdf_local_193 = (func() []byte {
    var __sdf_match_23 = __sdf_public_fn_373(__sdf_borrow_temporary(((*__sdf_p_186)).__sdf_field_323));
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var __sdf_local_191 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    _ = __sdf_local_191;
{
    return __sdf_local_191;
}
}
case 2: {
    var __sdf_local_192 = (__sdf_match_23).sdf_failure;
    _ = __sdf_local_192;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_192)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_193;
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_533 = ("location");
    _ = __sdf_local_533;
    var __sdf_local_534 = ("replacement");
    _ = __sdf_local_534;
    return []string{__sdf_local_533, __sdf_local_534};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_535 = (__sdf_local_190);
    _ = __sdf_local_535;
    var __sdf_local_536 = (__sdf_local_193);
    _ = __sdf_local_536;
    return [][]byte{__sdf_local_535, __sdf_local_536};
})()));
    });
  }
func __sdf_public_fn_357(__sdf_p_194 *__sdf_public_type_324, __sdf_p_195 *[]__sdf_public_type_337) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_198 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_354(__sdf_borrow_temporary(((*__sdf_p_194)).__sdf_field_325));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_196 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_196;
{
    return __sdf_local_196;
}
}
case 2: {
    var __sdf_local_197 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_197;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_197)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_198;
    var __sdf_local_202 = (__sdf_seq_generate((func() uint64 {
    var __sdf_local_537 = (__sdf_seq_copy_plain(((*__sdf_p_194)).__sdf_field_326));
    _ = __sdf_local_537;
    return __sdf_seq_len(__sdf_local_537);
})(), func(__sdf_local_199 uint64) []byte {
    var __sdf_match_42 = (func() __sdf_outcome[[]byte, string] {
    var __sdf_arg_43_0_0 = __sdf_integer_convert[uint64]((__sdf_local_199));
    _ = __sdf_arg_43_0_0;
    _ = __sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_194)).__sdf_field_326, __sdf_arg_43_0_0)));
    return __sdf_public_fn_356(__sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_194)).__sdf_field_326, __sdf_arg_43_0_0))), &(*__sdf_p_195));
})();
    _ = __sdf_match_42;
switch ((__sdf_match_42).sdf_tag) {
case 1: {
    var __sdf_local_200 = __sdf_bytes_copy((__sdf_match_42).sdf_success);
    _ = __sdf_local_200;
{
    return __sdf_local_200;
}
}
case 2: {
    var __sdf_local_201 = (__sdf_match_42).sdf_failure;
    _ = __sdf_local_201;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_201)}});
}
}
}
panic("invalid match tag");
}));
    _ = __sdf_local_202;
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_538 = ("message");
    _ = __sdf_local_538;
    var __sdf_local_539 = ("edits");
    _ = __sdf_local_539;
    return []string{__sdf_local_538, __sdf_local_539};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_540 = (__sdf_local_198);
    _ = __sdf_local_540;
    var __sdf_local_541 = __sdf_public_fn_348(&__sdf_local_202);
    _ = __sdf_local_541;
    return [][]byte{__sdf_local_540, __sdf_local_541};
})()));
    });
  }
func __sdf_public_fn_358(__sdf_p_203 *__sdf_public_type_327, __sdf_p_204 *[]__sdf_public_type_337) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_207 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_373(__sdf_borrow_temporary(((*__sdf_p_203)).__sdf_field_328));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_205 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_205;
{
    return __sdf_local_205;
}
}
case 2: {
    var __sdf_local_206 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_206;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_206)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_207;
    var __sdf_local_211 = (func() []byte {
    var __sdf_local_543 []byte;
    _ = &__sdf_local_543;
    {
    var __sdf_scoped_542 = __sdf_borrow_temporary(((*__sdf_p_203)).__sdf_field_329);
    _ = __sdf_scoped_542;
    __sdf_local_543 = (func() []byte {
    var __sdf_match_29 = (*__sdf_scoped_542);
    _ = __sdf_match_29;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    var __sdf_scoped_208 = &(__sdf_match_29).sdf_payload;
    _ = __sdf_scoped_208;
    var __sdf_match_32 = __sdf_public_fn_373(&(*__sdf_scoped_208));
    _ = __sdf_match_32;
switch ((__sdf_match_32).sdf_tag) {
case 1: {
    var __sdf_local_209 = __sdf_bytes_copy((__sdf_match_32).sdf_success);
    _ = __sdf_local_209;
{
    return __sdf_local_209;
}
}
case 2: {
    var __sdf_local_210 = (__sdf_match_32).sdf_failure;
    _ = __sdf_local_210;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_210)}});
}
}
}
panic("invalid match tag");
}
case 0: {
{
    return __sdf_public_fn_347();
}
}
}
panic("invalid match tag");
})();
    }
    return __sdf_local_543;
})();
    _ = __sdf_local_211;
    var __sdf_local_214 = (func() []byte {
    var __sdf_match_60 = __sdf_public_fn_354(__sdf_borrow_temporary(((*__sdf_p_203)).__sdf_field_330));
    _ = __sdf_match_60;
switch ((__sdf_match_60).sdf_tag) {
case 1: {
    var __sdf_local_212 = __sdf_bytes_copy((__sdf_match_60).sdf_success);
    _ = __sdf_local_212;
{
    return __sdf_local_212;
}
}
case 2: {
    var __sdf_local_213 = (__sdf_match_60).sdf_failure;
    _ = __sdf_local_213;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_213)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_214;
    var __sdf_local_218 = (func() []byte {
    var __sdf_local_545 []byte;
    _ = &__sdf_local_545;
    {
    var __sdf_scoped_544 = __sdf_borrow_temporary(((*__sdf_p_203)).__sdf_field_331);
    _ = __sdf_scoped_544;
    __sdf_local_545 = (func() []byte {
    var __sdf_match_87 = (*__sdf_scoped_544);
    _ = __sdf_match_87;
switch ((__sdf_match_87).sdf_tag) {
case 1: {
    var __sdf_scoped_215 = &(__sdf_match_87).sdf_payload;
    _ = __sdf_scoped_215;
    var __sdf_match_90 = __sdf_public_fn_352(&(*__sdf_scoped_215), &(*__sdf_p_204));
    _ = __sdf_match_90;
switch ((__sdf_match_90).sdf_tag) {
case 1: {
    var __sdf_local_216 = __sdf_bytes_copy((__sdf_match_90).sdf_success);
    _ = __sdf_local_216;
{
    return __sdf_local_216;
}
}
case 2: {
    var __sdf_local_217 = (__sdf_match_90).sdf_failure;
    _ = __sdf_local_217;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_217)}});
}
}
}
panic("invalid match tag");
}
case 0: {
{
    return __sdf_public_fn_347();
}
}
}
panic("invalid match tag");
})();
    }
    return __sdf_local_545;
})();
    _ = __sdf_local_218;
    var __sdf_local_222 = (__sdf_seq_generate((func() uint64 {
    var __sdf_local_546 = (__sdf_seq_copy_plain(((*__sdf_p_203)).__sdf_field_332));
    _ = __sdf_local_546;
    return __sdf_seq_len(__sdf_local_546);
})(), func(__sdf_local_219 uint64) []byte {
    var __sdf_match_137 = (func() __sdf_outcome[[]byte, string] {
    var __sdf_arg_138_0_0 = __sdf_integer_convert[uint64]((__sdf_local_219));
    _ = __sdf_arg_138_0_0;
    _ = __sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_203)).__sdf_field_332, __sdf_arg_138_0_0)));
    return __sdf_public_fn_355(__sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_203)).__sdf_field_332, __sdf_arg_138_0_0))), &(*__sdf_p_204));
})();
    _ = __sdf_match_137;
switch ((__sdf_match_137).sdf_tag) {
case 1: {
    var __sdf_local_220 = __sdf_bytes_copy((__sdf_match_137).sdf_success);
    _ = __sdf_local_220;
{
    return __sdf_local_220;
}
}
case 2: {
    var __sdf_local_221 = (__sdf_match_137).sdf_failure;
    _ = __sdf_local_221;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_221)}});
}
}
}
panic("invalid match tag");
}));
    _ = __sdf_local_222;
    var __sdf_local_226 = (__sdf_seq_generate((func() uint64 {
    var __sdf_local_547 = (__sdf_seq_copy_plain(((*__sdf_p_203)).__sdf_field_333));
    _ = __sdf_local_547;
    return __sdf_seq_len(__sdf_local_547);
})(), func(__sdf_local_223 uint64) []byte {
    var __sdf_match_183 = (func() __sdf_outcome[[]byte, string] {
    var __sdf_arg_184_0_0 = __sdf_integer_convert[uint64]((__sdf_local_223));
    _ = __sdf_arg_184_0_0;
    _ = __sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_203)).__sdf_field_333, __sdf_arg_184_0_0)));
    return __sdf_public_fn_354(__sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_203)).__sdf_field_333, __sdf_arg_184_0_0))));
})();
    _ = __sdf_match_183;
switch ((__sdf_match_183).sdf_tag) {
case 1: {
    var __sdf_local_224 = __sdf_bytes_copy((__sdf_match_183).sdf_success);
    _ = __sdf_local_224;
{
    return __sdf_local_224;
}
}
case 2: {
    var __sdf_local_225 = (__sdf_match_183).sdf_failure;
    _ = __sdf_local_225;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_225)}});
}
}
}
panic("invalid match tag");
}));
    _ = __sdf_local_226;
    var __sdf_local_230 = (__sdf_seq_generate((func() uint64 {
    var __sdf_local_548 = (__sdf_seq_copy_plain(((*__sdf_p_203)).__sdf_field_334));
    _ = __sdf_local_548;
    return __sdf_seq_len(__sdf_local_548);
})(), func(__sdf_local_227 uint64) []byte {
    var __sdf_match_229 = (func() __sdf_outcome[[]byte, string] {
    var __sdf_arg_230_0_0 = __sdf_integer_convert[uint64]((__sdf_local_227));
    _ = __sdf_arg_230_0_0;
    _ = __sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_203)).__sdf_field_334, __sdf_arg_230_0_0)));
    return __sdf_public_fn_357(__sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_203)).__sdf_field_334, __sdf_arg_230_0_0))), &(*__sdf_p_204));
})();
    _ = __sdf_match_229;
switch ((__sdf_match_229).sdf_tag) {
case 1: {
    var __sdf_local_228 = __sdf_bytes_copy((__sdf_match_229).sdf_success);
    _ = __sdf_local_228;
{
    return __sdf_local_228;
}
}
case 2: {
    var __sdf_local_229 = (__sdf_match_229).sdf_failure;
    _ = __sdf_local_229;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_229)}});
}
}
}
panic("invalid match tag");
}));
    _ = __sdf_local_230;
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_549 = ("severity");
    _ = __sdf_local_549;
    var __sdf_local_550 = ("code");
    _ = __sdf_local_550;
    var __sdf_local_551 = ("message");
    _ = __sdf_local_551;
    var __sdf_local_552 = ("primary");
    _ = __sdf_local_552;
    var __sdf_local_553 = ("labels");
    _ = __sdf_local_553;
    var __sdf_local_554 = ("notes");
    _ = __sdf_local_554;
    var __sdf_local_555 = ("fixes");
    _ = __sdf_local_555;
    return []string{__sdf_local_549, __sdf_local_550, __sdf_local_551, __sdf_local_552, __sdf_local_553, __sdf_local_554, __sdf_local_555};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_556 = (__sdf_local_207);
    _ = __sdf_local_556;
    var __sdf_local_557 = (__sdf_local_211);
    _ = __sdf_local_557;
    var __sdf_local_558 = (__sdf_local_214);
    _ = __sdf_local_558;
    var __sdf_local_559 = (__sdf_local_218);
    _ = __sdf_local_559;
    var __sdf_local_560 = __sdf_public_fn_348(&__sdf_local_222);
    _ = __sdf_local_560;
    var __sdf_local_561 = __sdf_public_fn_348(&__sdf_local_226);
    _ = __sdf_local_561;
    var __sdf_local_562 = __sdf_public_fn_348(&__sdf_local_230);
    _ = __sdf_local_562;
    return [][]byte{__sdf_local_556, __sdf_local_557, __sdf_local_558, __sdf_local_559, __sdf_local_560, __sdf_local_561, __sdf_local_562};
})()));
    });
  }
func __sdf_public_fn_359(__sdf_p_231 *__sdf_public_type_335, __sdf_p_232 *[]__sdf_public_type_337) __sdf_outcome[[]byte, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_236 = (__sdf_seq_generate((func() uint64 {
    var __sdf_local_563 = (__sdf_seq_copy_plain(((*__sdf_p_231)).__sdf_field_336));
    _ = __sdf_local_563;
    return __sdf_seq_len(__sdf_local_563);
})(), func(__sdf_local_233 uint64) []byte {
    var __sdf_match_21 = (func() __sdf_outcome[[]byte, string] {
    var __sdf_arg_22_0_0 = __sdf_integer_convert[uint64]((__sdf_local_233));
    _ = __sdf_arg_22_0_0;
    _ = __sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_231)).__sdf_field_336, __sdf_arg_22_0_0)));
    return __sdf_public_fn_358(__sdf_borrow_temporary((*__sdf_project_index(((*__sdf_p_231)).__sdf_field_336, __sdf_arg_22_0_0))), &(*__sdf_p_232));
})();
    _ = __sdf_match_21;
switch ((__sdf_match_21).sdf_tag) {
case 1: {
    var __sdf_local_234 = __sdf_bytes_copy((__sdf_match_21).sdf_success);
    _ = __sdf_local_234;
{
    return __sdf_local_234;
}
}
case 2: {
    var __sdf_local_235 = (__sdf_match_21).sdf_failure;
    _ = __sdf_local_235;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_235)}});
}
}
}
panic("invalid match tag");
}));
    _ = __sdf_local_236;
    return __sdf_public_fn_349(__sdf_borrow_temporary((func() []string {
    var __sdf_local_564 = ("diagnostics");
    _ = __sdf_local_564;
    return []string{__sdf_local_564};
})()), __sdf_borrow_temporary((func() [][]byte {
    var __sdf_local_565 = __sdf_public_fn_348(&__sdf_local_236);
    _ = __sdf_local_565;
    return [][]byte{__sdf_local_565};
})()));
    });
  }
func __sdf_public_fn_360(__sdf_p_237 string, __sdf_p_238 string) __sdf_public_type_311 {
    if !utf8.ValidString(__sdf_p_237) { panic("Invalid UTF-8") };
    if !utf8.ValidString(__sdf_p_238) { panic("Invalid UTF-8") };
{
    var __sdf_local_566 = (__sdf_p_237);
    _ = __sdf_local_566;
    var __sdf_local_567 = (__sdf_p_238);
    _ = __sdf_local_567;
    return __sdf_public_type_311{__sdf_field_312: __sdf_local_566, __sdf_field_313: __sdf_local_567};
}
  }
func __sdf_public_fn_361(__sdf_p_239 string, __sdf_p_240 __sdf_maybe[string], __sdf_p_241 []__sdf_public_type_311) __sdf_public_type_314 {
    if !utf8.ValidString(__sdf_p_239) { panic("Invalid UTF-8") };
{
    var __sdf_local_568 = (__sdf_p_239);
    _ = __sdf_local_568;
    var __sdf_local_569 = (__sdf_p_240);
    _ = __sdf_local_569;
    var __sdf_local_570 = (__sdf_p_241);
    _ = __sdf_local_570;
    return __sdf_public_type_314{__sdf_field_315: __sdf_local_568, __sdf_field_316: __sdf_local_569, __sdf_field_317: __sdf_local_570};
}
  }
func __sdf_public_fn_362(__sdf_p_242 __sdf_public_type_690, __sdf_p_243 __sdf_maybe[__sdf_public_type_314]) __sdf_public_type_318 {
{
    var __sdf_local_571 = (__sdf_p_242);
    _ = __sdf_local_571;
    var __sdf_local_572 = (__sdf_p_243);
    _ = __sdf_local_572;
    return __sdf_public_type_318{__sdf_field_319: __sdf_local_571, __sdf_field_320: __sdf_local_572};
}
  }
func __sdf_public_fn_363(__sdf_p_244 __sdf_public_type_690, __sdf_p_245 string) __sdf_public_type_321 {
    if !utf8.ValidString(__sdf_p_245) { panic("Invalid UTF-8") };
{
    var __sdf_local_573 = (__sdf_p_244);
    _ = __sdf_local_573;
    var __sdf_local_574 = (__sdf_p_245);
    _ = __sdf_local_574;
    return __sdf_public_type_321{__sdf_field_322: __sdf_local_573, __sdf_field_323: __sdf_local_574};
}
  }
func __sdf_public_fn_364(__sdf_p_246 __sdf_public_type_314, __sdf_p_247 []__sdf_public_type_321) __sdf_public_type_324 {
{
    var __sdf_local_575 = (__sdf_p_246);
    _ = __sdf_local_575;
    var __sdf_local_576 = (__sdf_p_247);
    _ = __sdf_local_576;
    return __sdf_public_type_324{__sdf_field_325: __sdf_local_575, __sdf_field_326: __sdf_local_576};
}
  }
func __sdf_public_fn_365(__sdf_p_248 string, __sdf_p_249 __sdf_maybe[string], __sdf_p_250 __sdf_public_type_314, __sdf_p_251 __sdf_maybe[__sdf_public_type_690], __sdf_p_252 []__sdf_public_type_318, __sdf_p_253 []__sdf_public_type_314, __sdf_p_254 []__sdf_public_type_324) __sdf_public_type_327 {
    if !utf8.ValidString(__sdf_p_248) { panic("Invalid UTF-8") };
{
    var __sdf_local_577 = (__sdf_p_248);
    _ = __sdf_local_577;
    var __sdf_local_578 = (__sdf_p_249);
    _ = __sdf_local_578;
    var __sdf_local_579 = (__sdf_p_250);
    _ = __sdf_local_579;
    var __sdf_local_580 = (__sdf_p_251);
    _ = __sdf_local_580;
    var __sdf_local_581 = (__sdf_p_252);
    _ = __sdf_local_581;
    var __sdf_local_582 = (__sdf_p_253);
    _ = __sdf_local_582;
    var __sdf_local_583 = (__sdf_p_254);
    _ = __sdf_local_583;
    return __sdf_public_type_327{__sdf_field_328: __sdf_local_577, __sdf_field_329: __sdf_local_578, __sdf_field_330: __sdf_local_579, __sdf_field_331: __sdf_local_580, __sdf_field_332: __sdf_local_581, __sdf_field_333: __sdf_local_582, __sdf_field_334: __sdf_local_583};
}
  }
func __sdf_public_fn_366(__sdf_p_255 []__sdf_public_type_327) __sdf_public_type_335 {
{
    var __sdf_local_584 = (__sdf_p_255);
    _ = __sdf_local_584;
    return __sdf_public_type_335{__sdf_field_336: __sdf_local_584};
}
  }
func __sdf_public_fn_367(__sdf_p_256 string, __sdf_p_257 []byte) __sdf_public_type_337 {
    if !utf8.ValidString(__sdf_p_256) { panic("Invalid UTF-8") };
{
    var __sdf_local_585 = (__sdf_p_256);
    _ = __sdf_local_585;
    var __sdf_local_586 = (__sdf_p_257);
    _ = __sdf_local_586;
    return __sdf_public_type_337{__sdf_field_338: __sdf_local_585, __sdf_field_339: __sdf_local_586};
}
  }
func __sdf_public_fn_368(__sdf_p_258 *string) __sdf_outcome[[]byte, string] {
    if !utf8.ValidString((*__sdf_p_258)) { panic("Invalid UTF-8") };
    var __sdf_match_1 = (__sdf_public_fn_685((((*__sdf_p_258))), (uint64(18446744073709551615))));
    _ = __sdf_match_1;
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    var __sdf_local_259 = __sdf_bytes_copy((__sdf_match_1).sdf_success);
    _ = __sdf_local_259;
{
    return __sdf_outcome[[]byte, string]{sdf_tag: 1, sdf_success: (__sdf_local_259)};
}
}
case 2: {
{
    return __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: ("invalid-text")};
}
}
}
panic("invalid match tag");
  }
func __sdf_public_fn_369(__sdf_p_260 *[]byte) __sdf_outcome[string, string] {
    var __sdf_match_1 = (__sdf_public_fn_686(((__sdf_bytes_copy((*__sdf_p_260)))), (uint64(18446744073709551615))));
    _ = __sdf_match_1;
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    var __sdf_local_261 = (__sdf_match_1).sdf_success;
    _ = __sdf_local_261;
{
    return __sdf_outcome[string, string]{sdf_tag: 1, sdf_success: (__sdf_local_261)};
}
}
case 2: {
{
    return __sdf_outcome[string, string]{sdf_tag: 2, sdf_failure: ("invalid-text")};
}
}
}
panic("invalid match tag");
  }
func __sdf_public_fn_370(__sdf_p_262 *[][]byte) []byte {
    var __sdf_local_263 = []byte{};
    _ = __sdf_local_263;
    for _, __sdf_each_264 := range (__sdf_seq_copy((*__sdf_p_262), __sdf_bytes_copy)) {
    var __sdf_local_264 = __sdf_bytes_copy(__sdf_each_264);
    _ = __sdf_local_264;
    _ = (func() []byte {
    var __sdf_local_588 = (__sdf_public_fn_687((__sdf_local_263), ((__sdf_local_264))));
    _ = __sdf_local_588;
    __sdf_local_263 = __sdf_local_588;
    return __sdf_local_263;
})();
    }
{
    return __sdf_local_263;
}
  }
func __sdf_public_fn_371(__sdf_p_265 *uint64) []byte {
    var __sdf_local_266 = (((*__sdf_p_265)));
    _ = __sdf_local_266;
    var __sdf_local_267 = []byte{};
    _ = __sdf_local_267;
    {
__sdf_loop_token_589 := new(byte);
for {
    if __sdf_loop_phase(__sdf_loop_token_589, func() uint8 {
    var __sdf_local_268 = (func() byte {
    var __sdf_local_596 = (func() uint64 {
    var __sdf_local_594 = (uint64(48));
    _ = __sdf_local_594;
    var __sdf_local_595 = (func() uint64 {
    var __sdf_local_592 = (__sdf_local_266);
    _ = __sdf_local_592;
    var __sdf_local_593 = (uint64(10));
    _ = __sdf_local_593;
    return __sdf_integer_op(__sdf_local_592, __sdf_local_593, '%');
})();
    _ = __sdf_local_595;
    return __sdf_integer_op(__sdf_local_594, __sdf_local_595, '+');
})();
    _ = __sdf_local_596;
    return __sdf_integer_convert[byte](__sdf_local_596);
})();
    _ = __sdf_local_268;
    _ = (func() []byte {
    var __sdf_local_597 = (__sdf_public_fn_687([]byte{(__sdf_local_268)}, (__sdf_local_267)));
    _ = __sdf_local_597;
    __sdf_local_267 = __sdf_local_597;
    return __sdf_local_267;
})();
    _ = (func() uint64 {
    var __sdf_local_600 = (func() uint64 {
    var __sdf_local_598 = (__sdf_local_266);
    _ = __sdf_local_598;
    var __sdf_local_599 = (uint64(10));
    _ = __sdf_local_599;
    return __sdf_integer_op(__sdf_local_598, __sdf_local_599, '/');
})();
    _ = __sdf_local_600;
    __sdf_local_266 = __sdf_local_600;
    return __sdf_local_266;
})();
    return 0;
    }) == 2 { break; }
    if __sdf_loop_phase(__sdf_loop_token_589, func() uint8 {
    if (!((func() bool {
    var __sdf_local_590 = (__sdf_local_266);
    _ = __sdf_local_590;
    var __sdf_local_591 = __sdf_integer_convert[uint64]((int32(0)));
    _ = __sdf_local_591;
    return (__sdf_local_590 > __sdf_local_591);
})())) {
    return 2;
    }
    return 0;
    }) == 2 { break; }
    }
    }
{
    return __sdf_local_267;
}
  }
func __sdf_public_fn_372(__sdf_p_269 *byte) byte {
{
if ((func() bool {
    var __sdf_local_601 = __sdf_integer_convert[int32](((*__sdf_p_269)));
    _ = __sdf_local_601;
    var __sdf_local_602 = (int32(10));
    _ = __sdf_local_602;
    return (__sdf_local_601 < __sdf_local_602);
})()) {
{
    var __sdf_local_605 = (func() int32 {
    var __sdf_local_603 = (int32(48));
    _ = __sdf_local_603;
    var __sdf_local_604 = __sdf_integer_convert[int32](((*__sdf_p_269)));
    _ = __sdf_local_604;
    return __sdf_integer_op(__sdf_local_603, __sdf_local_604, '+');
})();
    _ = __sdf_local_605;
    return __sdf_integer_convert[byte](__sdf_local_605);
}
} else {
{
    var __sdf_local_608 = (func() int32 {
    var __sdf_local_606 = (int32(87));
    _ = __sdf_local_606;
    var __sdf_local_607 = __sdf_integer_convert[int32](((*__sdf_p_269)));
    _ = __sdf_local_607;
    return __sdf_integer_op(__sdf_local_606, __sdf_local_607, '+');
})();
    _ = __sdf_local_608;
    return __sdf_integer_convert[byte](__sdf_local_608);
}
}
}
  }
func __sdf_public_fn_373(__sdf_p_270 *string) __sdf_outcome[[]byte, string] {
    if !utf8.ValidString((*__sdf_p_270)) { panic("Invalid UTF-8") };
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]byte, string] {
    var __sdf_local_273 = (func() []byte {
    var __sdf_match_2 = __sdf_public_fn_368(&(*__sdf_p_270));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_271 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    _ = __sdf_local_271;
{
    return __sdf_local_271;
}
}
case 2: {
    var __sdf_local_272 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_272;
{
    panic(__sdf_function_return[__sdf_outcome[[]byte, string]]{__sdf_return_token, __sdf_outcome[[]byte, string]{sdf_tag: 2, sdf_failure: (__sdf_local_272)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_273;
    var __sdf_local_274 = []byte{(byte(34))};
    _ = __sdf_local_274;
    {
    var __sdf_local_275 = (uint64(0));
    _ = __sdf_local_275;
    for (func() bool {
    var __sdf_local_610 = (__sdf_local_275);
    _ = __sdf_local_610;
    var __sdf_local_611 = __sdf_bytes_len((__sdf_local_273));
    _ = __sdf_local_611;
    return (__sdf_local_610 < __sdf_local_611);
})() {
    var __sdf_local_276 = __sdf_bytes_read((__sdf_local_273), (__sdf_local_275));
    _ = __sdf_local_276;
    var __sdf_local_277 = ((func() []byte {
if ((func() bool {
    var __sdf_local_612 = __sdf_integer_convert[int32]((__sdf_local_276));
    _ = __sdf_local_612;
    var __sdf_local_613 = (int32(32));
    _ = __sdf_local_613;
    return (__sdf_local_612 < __sdf_local_613);
})()) {
    return []byte{(byte(92)), (byte(117)), (byte(48)), (byte(48)), __sdf_public_fn_372(__sdf_borrow_temporary((func() byte {
    var __sdf_local_616 = (func() int32 {
    var __sdf_local_614 = __sdf_integer_convert[int32]((__sdf_local_276));
    _ = __sdf_local_614;
    var __sdf_local_615 = (int32(16));
    _ = __sdf_local_615;
    return __sdf_integer_op(__sdf_local_614, __sdf_local_615, '/');
})();
    _ = __sdf_local_616;
    return __sdf_integer_convert[byte](__sdf_local_616);
})())), __sdf_public_fn_372(__sdf_borrow_temporary((func() byte {
    var __sdf_local_619 = (func() int32 {
    var __sdf_local_617 = __sdf_integer_convert[int32]((__sdf_local_276));
    _ = __sdf_local_617;
    var __sdf_local_618 = (int32(16));
    _ = __sdf_local_618;
    return __sdf_integer_op(__sdf_local_617, __sdf_local_618, '%');
})();
    _ = __sdf_local_619;
    return __sdf_integer_convert[byte](__sdf_local_619);
})()))};
} else {
{
if ((func() bool {
    var __sdf_local_620 = __sdf_integer_convert[int32]((__sdf_local_276));
    _ = __sdf_local_620;
    var __sdf_local_621 = (int32(34));
    _ = __sdf_local_621;
    return (__sdf_local_620 == __sdf_local_621);
})()) {
    return []byte{(byte(92)), (__sdf_local_276)};
} else {
{
if ((func() bool {
    var __sdf_local_622 = __sdf_integer_convert[int32]((__sdf_local_276));
    _ = __sdf_local_622;
    var __sdf_local_623 = (int32(92));
    _ = __sdf_local_623;
    return (__sdf_local_622 == __sdf_local_623);
})()) {
    return []byte{(byte(92)), (__sdf_local_276)};
} else {
    return []byte{(__sdf_local_276)};
}
}
}
}
}
})());
    _ = __sdf_local_277;
    _ = (func() []byte {
    var __sdf_local_624 = (__sdf_public_fn_687((__sdf_local_274), (__sdf_local_277)));
    _ = __sdf_local_624;
    __sdf_local_274 = __sdf_local_624;
    return __sdf_local_274;
})();
    __sdf_local_275 = __sdf_integer_op(__sdf_local_275, uint64(1), '+');
    }
    }
{
    return __sdf_outcome[[]byte, string]{sdf_tag: 1, sdf_success: (__sdf_public_fn_687((__sdf_local_274), []byte{(byte(34))}))};
}
    });
  }
func __sdf_public_fn_374(__sdf_p_278 __sdf_public_type_335, __sdf_p_279 []__sdf_public_type_337) __sdf_outcome[string, string] {
    var __sdf_match_1 = __sdf_public_fn_346(&__sdf_p_278, &__sdf_p_279);
    _ = __sdf_match_1;
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    var __sdf_local_280 = __sdf_bytes_copy((__sdf_match_1).sdf_success);
    _ = __sdf_local_280;
    return __sdf_public_fn_369(&__sdf_local_280);
}
case 2: {
    var __sdf_local_281 = (__sdf_match_1).sdf_failure;
    _ = __sdf_local_281;
{
    return __sdf_outcome[string, string]{sdf_tag: 2, sdf_failure: (__sdf_local_281)};
}
}
}
panic("invalid match tag");
  }
func __sdf_public_fn_375(__sdf_p_282 __sdf_public_type_335, __sdf_p_283 []__sdf_public_type_337) __sdf_outcome[string, string] {
    var __sdf_match_1 = __sdf_public_fn_359(&__sdf_p_282, &__sdf_p_283);
    _ = __sdf_match_1;
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    var __sdf_local_284 = __sdf_bytes_copy((__sdf_match_1).sdf_success);
    _ = __sdf_local_284;
    return __sdf_public_fn_369(&__sdf_local_284);
}
case 2: {
    var __sdf_local_285 = (__sdf_match_1).sdf_failure;
    _ = __sdf_local_285;
{
    return __sdf_outcome[string, string]{sdf_tag: 2, sdf_failure: (__sdf_local_285)};
}
}
}
panic("invalid match tag");
  }
func __sdf_public_fn_376(__sdf_p_286 string) struct{} {
    if !utf8.ValidString(__sdf_p_286) { panic("Invalid UTF-8") };
    _ = (__sdf_public_fn_678((__sdf_p_286)));
    return struct{}{};
  }
func __sdf_public_fn_377(__sdf_p_287 *__sdf_public_type_690, __sdf_p_288 *[]__sdf_public_type_337) __sdf_outcome[__sdf_public_type_340, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[__sdf_public_type_340, string] {
    _ = (func() struct{} {
    {
    var __sdf_scoped_672 = __sdf_borrow_temporary(((*__sdf_p_287)).__sdf_field_715);
    _ = __sdf_scoped_672;
    _ = (func() struct{} {
    var __sdf_match_7 = (*__sdf_scoped_672);
    _ = __sdf_match_7;
switch ((__sdf_match_7).sdf_tag) {
case 1: {
    var __sdf_scoped_289 = &(__sdf_match_7).sdf_payload;
    _ = __sdf_scoped_289;
    {
    }
    {
__sdf_loop_token_625 := new(byte);
    for _, __sdf_each_290 := range (__sdf_seq_copy_plain((*__sdf_p_288))) {
    var __sdf_local_290 = __sdf_each_290;
    _ = __sdf_local_290;
    if __sdf_loop_phase(__sdf_loop_token_625, func() uint8 {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_627 = (func() string {
    var __sdf_local_626 = (__sdf_local_290);
    _ = __sdf_local_626;
    return (__sdf_local_626).__sdf_field_338;
})();
    _ = __sdf_local_627;
    var __sdf_local_628 = (((*__sdf_p_287)).__sdf_field_712);
    _ = __sdf_local_628;
    return (__sdf_local_627 != __sdf_local_628);
})()) {
    panic(__sdf_loop_transfer{__sdf_loop_token_625, 1});
} else {
{
    return struct{}{};
}
}
})());
    var __sdf_local_291 = ((((*__sdf_p_287)).__sdf_field_712));
    _ = __sdf_local_291;
    var __sdf_local_292 = ((func() []byte {
    var __sdf_local_629 = (__sdf_local_290);
    _ = __sdf_local_629;
    return __sdf_bytes_copy((__sdf_local_629).__sdf_field_339);
})());
    _ = __sdf_local_292;
    var __sdf_local_293 = ((((*__sdf_p_287)).__sdf_field_713));
    _ = __sdf_local_293;
    var __sdf_local_294 = ((((*__sdf_p_287)).__sdf_field_714));
    _ = __sdf_local_294;
    var __sdf_local_297 = (func() __sdf_public_type_690 {
    var __sdf_match_111 = (__sdf_public_fn_699(((__sdf_local_291)), ((__sdf_local_292)), ((__sdf_local_293)), (__sdf_local_294)));
    _ = __sdf_match_111;
switch ((__sdf_match_111).sdf_tag) {
case 1: {
    var __sdf_local_295 = (__sdf_match_111).sdf_success;
    _ = __sdf_local_295;
{
    return __sdf_local_295;
}
}
case 2: {
    var __sdf_local_296 = (__sdf_match_111).sdf_failure;
    _ = __sdf_local_296;
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_340, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_340, string]{sdf_tag: 2, sdf_failure: (__sdf_local_296)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_297;
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_631 = (func() []byte {
    var __sdf_local_630 = (__sdf_local_297);
    _ = __sdf_local_630;
    return __sdf_bytes_copy((__sdf_local_630).__sdf_field_716);
})();
    _ = __sdf_local_631;
    var __sdf_local_632 = (__sdf_bytes_copy(((*__sdf_p_287)).__sdf_field_716));
    _ = __sdf_local_632;
    return (!__sdf_bytes_equal(__sdf_local_631, __sdf_local_632));
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_340, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_340, string]{sdf_tag: 2, sdf_failure: ("source-snapshot-mismatch")}});
}
} else {
{
    return struct{}{};
}
}
})());
    var __sdf_local_298 = (uint64(0));
    _ = __sdf_local_298;
    {
    var __sdf_local_299 = (uint64(0));
    _ = __sdf_local_299;
    for (func() bool {
    var __sdf_local_634 = (__sdf_local_299);
    _ = __sdf_local_634;
    var __sdf_local_635 = (__sdf_local_293);
    _ = __sdf_local_635;
    return (__sdf_local_634 < __sdf_local_635);
})() {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_636 = __sdf_integer_convert[int32](__sdf_bytes_read((__sdf_local_292), (__sdf_local_299)));
    _ = __sdf_local_636;
    var __sdf_local_637 = (int32(10));
    _ = __sdf_local_637;
    return (__sdf_local_636 == __sdf_local_637);
})()) {
    _ = (func() uint64 {
    var __sdf_local_640 = (func() uint64 {
    var __sdf_local_638 = (__sdf_local_299);
    _ = __sdf_local_638;
    var __sdf_local_639 = (uint64(1));
    _ = __sdf_local_639;
    return __sdf_integer_op(__sdf_local_638, __sdf_local_639, '+');
})();
    _ = __sdf_local_640;
    __sdf_local_298 = __sdf_local_640;
    return __sdf_local_298;
})();
{
    return struct{}{};
}
} else {
{
    return struct{}{};
}
}
})());
    __sdf_local_299 = __sdf_integer_op(__sdf_local_299, uint64(1), '+');
    }
    }
    var __sdf_local_300 = (__sdf_local_293);
    _ = __sdf_local_300;
    for ((func() bool {
if ((func() bool {
    var __sdf_local_642 = (__sdf_local_300);
    _ = __sdf_local_642;
    var __sdf_local_643 = __sdf_bytes_len((__sdf_local_292));
    _ = __sdf_local_643;
    return (__sdf_local_642 < __sdf_local_643);
})()) {
{
if ((func() bool {
    var __sdf_local_644 = __sdf_integer_convert[int32](__sdf_bytes_read((__sdf_local_292), (__sdf_local_300)));
    _ = __sdf_local_644;
    var __sdf_local_645 = (int32(10));
    _ = __sdf_local_645;
    return (__sdf_local_644 != __sdf_local_645);
})()) {
    _ = (func() uint64 {
    var __sdf_local_648 = (func() uint64 {
    var __sdf_local_646 = (__sdf_local_300);
    _ = __sdf_local_646;
    var __sdf_local_647 = (uint64(1));
    _ = __sdf_local_647;
    return __sdf_integer_op(__sdf_local_646, __sdf_local_647, '+');
})();
    _ = __sdf_local_648;
    __sdf_local_300 = __sdf_local_648;
    return __sdf_local_300;
})();
{
    return true;
}
} else {
{
    return false;
}
}
}
} else {
{
    return false;
}
}
})()) {
    }
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_649 = (__sdf_local_300);
    _ = __sdf_local_649;
    var __sdf_local_650 = __sdf_bytes_len((__sdf_local_292));
    _ = __sdf_local_650;
    return (__sdf_local_649 < __sdf_local_650);
})()) {
{
if ((func() bool {
    var __sdf_local_651 = (__sdf_local_300);
    _ = __sdf_local_651;
    var __sdf_local_652 = (__sdf_local_298);
    _ = __sdf_local_652;
    return (__sdf_local_651 > __sdf_local_652);
})()) {
{
if ((func() bool {
    var __sdf_local_655 = __sdf_integer_convert[int32](__sdf_bytes_read((__sdf_local_292), (func() uint64 {
    var __sdf_local_653 = (__sdf_local_300);
    _ = __sdf_local_653;
    var __sdf_local_654 = (uint64(1));
    _ = __sdf_local_654;
    return __sdf_integer_op(__sdf_local_653, __sdf_local_654, '-');
})()));
    _ = __sdf_local_655;
    var __sdf_local_656 = (int32(13));
    _ = __sdf_local_656;
    return (__sdf_local_655 == __sdf_local_656);
})()) {
    _ = (func() uint64 {
    var __sdf_local_659 = (func() uint64 {
    var __sdf_local_657 = (__sdf_local_300);
    _ = __sdf_local_657;
    var __sdf_local_658 = (uint64(1));
    _ = __sdf_local_658;
    return __sdf_integer_op(__sdf_local_657, __sdf_local_658, '-');
})();
    _ = __sdf_local_659;
    __sdf_local_300 = __sdf_local_659;
    return __sdf_local_300;
})();
{
    return struct{}{};
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
})());
    var __sdf_local_303 = (func() __sdf_maybe[__sdf_public_type_690] {
    var __sdf_match_583 = (__sdf_public_fn_699((__sdf_local_291), (__sdf_local_292), (__sdf_local_298), (__sdf_local_300)));
    _ = __sdf_match_583;
switch ((__sdf_match_583).sdf_tag) {
case 1: {
    var __sdf_local_301 = (__sdf_match_583).sdf_success;
    _ = __sdf_local_301;
{
    return __sdf_maybe[__sdf_public_type_690]{sdf_tag: 1, sdf_payload: (__sdf_local_301)};
}
}
case 2: {
    var __sdf_local_302 = (__sdf_match_583).sdf_failure;
    _ = __sdf_local_302;
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_340, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_340, string]{sdf_tag: 2, sdf_failure: (__sdf_local_302)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_303;
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_340, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_340, string]{sdf_tag: 1, sdf_success: ((func() __sdf_public_type_340 {
    var __sdf_local_304 = __sdf_public_fn_378(&__sdf_local_297, &__sdf_local_303);
    _ = __sdf_local_304;
    return (func() __sdf_public_type_340 {
    var __sdf_local_662 = (func() __sdf_public_type_690 {
    var __sdf_local_660 = (__sdf_local_304);
    _ = __sdf_local_660;
    return (__sdf_local_660).__sdf_field_341;
})();
    _ = __sdf_local_662;
    var __sdf_local_663 = (func() __sdf_maybe[__sdf_public_type_690] {
    var __sdf_local_661 = (__sdf_local_304);
    _ = __sdf_local_661;
    return __sdf_maybe_copy_plain((__sdf_local_661).__sdf_field_342);
})();
    _ = __sdf_local_663;
    return __sdf_public_type_340{__sdf_field_341: __sdf_local_662, __sdf_field_342: __sdf_local_663};
})();
})())}});
}
    }) == 2 { break; }
    }
    }
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_340, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_340, string]{sdf_tag: 1, sdf_success: ((func() __sdf_public_type_340 {
    var __sdf_local_305 = (func() __sdf_public_type_340 {
    var __sdf_arg_692_1 = (__sdf_maybe[__sdf_public_type_690]{});
    _ = __sdf_arg_692_1;
    return __sdf_public_fn_378(&(*__sdf_p_287), __sdf_borrow_temporary(__sdf_arg_692_1));
})();
    _ = __sdf_local_305;
    return (func() __sdf_public_type_340 {
    var __sdf_local_666 = (func() __sdf_public_type_690 {
    var __sdf_local_664 = (__sdf_local_305);
    _ = __sdf_local_664;
    return (__sdf_local_664).__sdf_field_341;
})();
    _ = __sdf_local_666;
    var __sdf_local_667 = (func() __sdf_maybe[__sdf_public_type_690] {
    var __sdf_local_665 = (__sdf_local_305);
    _ = __sdf_local_665;
    return __sdf_maybe_copy_plain((__sdf_local_665).__sdf_field_342);
})();
    _ = __sdf_local_667;
    return __sdf_public_type_340{__sdf_field_341: __sdf_local_666, __sdf_field_342: __sdf_local_667};
})();
})())}});
}
}
case 0: {
    {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_340, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_340, string]{sdf_tag: 1, sdf_success: ((func() __sdf_public_type_340 {
    var __sdf_local_306 = (func() __sdf_public_type_340 {
    var __sdf_arg_747_1 = (__sdf_maybe[__sdf_public_type_690]{});
    _ = __sdf_arg_747_1;
    return __sdf_public_fn_378(&(*__sdf_p_287), __sdf_borrow_temporary(__sdf_arg_747_1));
})();
    _ = __sdf_local_306;
    return (func() __sdf_public_type_340 {
    var __sdf_local_670 = (func() __sdf_public_type_690 {
    var __sdf_local_668 = (__sdf_local_306);
    _ = __sdf_local_668;
    return (__sdf_local_668).__sdf_field_341;
})();
    _ = __sdf_local_670;
    var __sdf_local_671 = (func() __sdf_maybe[__sdf_public_type_690] {
    var __sdf_local_669 = (__sdf_local_306);
    _ = __sdf_local_669;
    return __sdf_maybe_copy_plain((__sdf_local_669).__sdf_field_342);
})();
    _ = __sdf_local_671;
    return __sdf_public_type_340{__sdf_field_341: __sdf_local_670, __sdf_field_342: __sdf_local_671};
})();
})())}});
}
    }
}
}
panic("invalid match tag");
})();
    panic("unreachable transfer");
    }
})();
    panic("unreachable transfer");
    });
  }
func __sdf_public_fn_378(__sdf_p_307 *__sdf_public_type_690, __sdf_p_308 *__sdf_maybe[__sdf_public_type_690]) __sdf_public_type_340 {
    var __sdf_local_309 __sdf_public_type_690;
    _ = &__sdf_local_309;
    var __sdf_local_310 = (__sdf_maybe[__sdf_public_type_690]{});
    _ = __sdf_local_310;
    _ = (func() __sdf_public_type_690 {
    var __sdf_local_673 = (((*__sdf_p_307)));
    _ = __sdf_local_673;
    __sdf_local_309 = __sdf_local_673;
    return __sdf_local_309;
})();
    _ = (func() __sdf_maybe[__sdf_public_type_690] {
    var __sdf_local_674 = ((__sdf_maybe_copy_plain((*__sdf_p_308))));
    _ = __sdf_local_674;
    __sdf_local_310 = __sdf_local_674;
    return __sdf_local_310;
})();
{
    var __sdf_local_675 = (__sdf_local_309);
    _ = __sdf_local_675;
    var __sdf_local_676 = (__sdf_local_310);
    _ = __sdf_local_676;
    return __sdf_public_type_340{__sdf_field_341: __sdf_local_675, __sdf_field_342: __sdf_local_676};
}
  }
func __sdf_public_fn_678(__sdf_p_677 string) struct{} {
    if !utf8.ValidString(__sdf_p_677) { panic("Invalid UTF-8") };
    __sdf_write_line(__sdf_p_677);
    return struct{}{};
  }
func __sdf_public_fn_685(__sdf_p_679 string, __sdf_p_680 uint64) __sdf_outcome[[]byte, __sdf_public_type_7] {
    if !utf8.ValidString(__sdf_p_679) { panic("Invalid UTF-8") };
    return __sdf_public_fn_16(__sdf_p_679, __sdf_p_680);
  }
func __sdf_public_fn_686(__sdf_p_681 []byte, __sdf_p_682 uint64) __sdf_outcome[string, __sdf_public_type_7] {
    return __sdf_public_fn_13(__sdf_p_681, __sdf_p_682);
  }
func __sdf_public_fn_687(__sdf_p_683 []byte, __sdf_p_684 []byte) []byte {
    return __sdf_bytes_concat(__sdf_p_683, __sdf_p_684);
  }
func __sdf_public_fn_699(__sdf_p_738 string, __sdf_p_739 []byte, __sdf_p_740 uint64, __sdf_p_741 uint64) __sdf_outcome[__sdf_public_type_690, string] {
    if !utf8.ValidString(__sdf_p_738) { panic("Invalid UTF-8") };
    return __sdf_public_in_result(__sdf_dependency_0.TextLocation(__sdf_public_string(__sdf_p_738), append([]byte(nil), __sdf_p_739...), __sdf_p_740, __sdf_p_741), func(value __sdf_dependency_0.Location) __sdf_public_type_690 { return __sdf_public_in_690(value) }, func(value string) string { return __sdf_public_string(value) });
  }

type __sdf_public_native_type_690 = __sdf_dependency_0.Location
type __sdf_public_native_type_693 = __sdf_dependency_0.TextRange
type __sdf_public_native_type_691 = __sdf_dependency_0.Position
