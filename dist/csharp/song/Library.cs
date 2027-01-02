using __sdf_public_native_type_690 = global::@provenance.@Location;
using __sdf_public_native_type_693 = global::@provenance.@TextRange;
using __sdf_public_native_type_691 = global::@provenance.@Position;
using __SdfPublicRuntime = global::@provenance_runtime;
namespace @core_diag;
internal readonly record struct SdfUnitValue;
public readonly struct __SdfMaybe<T> {
    internal byte sdf_tag { get; init; }
    internal T sdf_payload { get; init; }
}
public readonly struct __SdfOutcome<T, E> {
    internal byte sdf_tag { get; init; }
    internal T sdf_success { get; init; }
    internal E sdf_failure { get; init; }
}
internal readonly struct @__sdf_public_type_2 {
  internal ulong @__sdf_field_0 { get; init; }
  internal ulong @__sdf_field_1 { get; init; }
}
internal readonly struct @__sdf_public_type_4 {
  internal ulong @__sdf_field_3 { get; init; }
}
internal readonly struct @__sdf_public_type_7 {
  internal ulong sdf_tag { get; init; }
  internal @__sdf_public_type_2 sdf_variant_5 { get; init; }
  internal @__sdf_public_type_4 sdf_variant_6 { get; init; }
}
internal readonly struct @__sdf_public_type_311 {
  internal string @__sdf_field_312 { get; init; }
  internal string @__sdf_field_313 { get; init; }
}
internal readonly struct @__sdf_public_type_314 {
  internal string @__sdf_field_315 { get; init; }
  internal __SdfMaybe<string> @__sdf_field_316 { get; init; }
  internal @__sdf_public_type_311[] @__sdf_field_317 { get; init; }
}
internal readonly struct @__sdf_public_type_318 {
  internal @__sdf_public_type_690 @__sdf_field_319 { get; init; }
  internal __SdfMaybe<@__sdf_public_type_314> @__sdf_field_320 { get; init; }
}
internal readonly struct @__sdf_public_type_321 {
  internal @__sdf_public_type_690 @__sdf_field_322 { get; init; }
  internal string @__sdf_field_323 { get; init; }
}
internal readonly struct @__sdf_public_type_324 {
  internal @__sdf_public_type_314 @__sdf_field_325 { get; init; }
  internal @__sdf_public_type_321[] @__sdf_field_326 { get; init; }
}
internal readonly struct @__sdf_public_type_327 {
  internal string @__sdf_field_328 { get; init; }
  internal __SdfMaybe<string> @__sdf_field_329 { get; init; }
  internal @__sdf_public_type_314 @__sdf_field_330 { get; init; }
  internal __SdfMaybe<@__sdf_public_type_690> @__sdf_field_331 { get; init; }
  internal @__sdf_public_type_318[] @__sdf_field_332 { get; init; }
  internal @__sdf_public_type_314[] @__sdf_field_333 { get; init; }
  internal @__sdf_public_type_324[] @__sdf_field_334 { get; init; }
}
internal readonly struct @__sdf_public_type_335 {
  internal @__sdf_public_type_327[] @__sdf_field_336 { get; init; }
}
internal readonly struct @__sdf_public_type_337 {
  internal string @__sdf_field_338 { get; init; }
  internal byte[] @__sdf_field_339 { get; init; }
}
internal readonly struct @__sdf_public_type_340 {
  internal @__sdf_public_type_690 @__sdf_field_341 { get; init; }
  internal __SdfMaybe<@__sdf_public_type_690> @__sdf_field_342 { get; init; }
}
internal readonly struct @__sdf_public_type_688 {
  internal string @__sdf_field_705 { get; init; }
  internal string @__sdf_field_706 { get; init; }
  internal string @__sdf_field_707 { get; init; }
}
internal readonly struct @__sdf_public_type_689 {
  internal @__sdf_public_type_688 @__sdf_field_708 { get; init; }
  internal string @__sdf_field_709 { get; init; }
  internal @__sdf_public_type_690[] @__sdf_field_710 { get; init; }
  internal @__sdf_public_type_692[] @__sdf_field_711 { get; init; }
}
internal readonly struct @__sdf_public_type_690 {
  internal string @__sdf_field_712 { get; init; }
  internal ulong @__sdf_field_713 { get; init; }
  internal ulong @__sdf_field_714 { get; init; }
  internal __SdfMaybe<@__sdf_public_type_693> @__sdf_field_715 { get; init; }
  internal byte[] @__sdf_field_716 { get; init; }
}
internal readonly struct @__sdf_public_type_691 {
  internal ulong @__sdf_field_717 { get; init; }
  internal ulong @__sdf_field_718 { get; init; }
  internal ulong @__sdf_field_719 { get; init; }
}
internal readonly struct @__sdf_public_type_692 {
  internal string @__sdf_field_720 { get; init; }
  internal @__sdf_public_type_688 @__sdf_field_721 { get; init; }
}
internal readonly struct @__sdf_public_type_693 {
  internal @__sdf_public_type_691 @__sdf_field_722 { get; init; }
  internal @__sdf_public_type_691 @__sdf_field_723 { get; init; }
}
public static partial class Api {
  private static void SdfValidateString(string value) {
    if (value is null) throw new global::System.ArgumentNullException(nameof(value));
    for (int i = 0; i < value.Length; i++) {
      if (!char.IsSurrogate(value[i])) continue;
      if (!char.IsHighSurrogate(value[i]) || ++i == value.Length || !char.IsLowSurrogate(value[i]))
        throw new global::System.ArgumentException("Invalid UTF-16", nameof(value));
    }
  }
  private static bool SdfLoopCondition(bool value) => value;
  private static int __sdf_shift_count(uint count, uint width) => count < width
      ? (int)count : throw new global::System.OverflowException("integer shift out of range");
  private static global::System.Numerics.BigInteger SdfIntegerOp(global::System.Numerics.BigInteger left,
      global::System.Numerics.BigInteger right, char operation, global::System.Numerics.BigInteger minimum) {
    if ((operation == '/' || operation == '%') && left == minimum && right == -1)
      throw new global::System.OverflowException();
    return operation switch {
      '+' => left + right,
      '-' => left - right,
      '*' => left * right,
      '/' => left / right,
      _ => left % right
    };
  }

private static float __sdf_f32(float value) => float.IsNaN(value)
    ? global::System.BitConverter.Int32BitsToSingle(0x7fc00000) : value;
private static double __sdf_f64(double value) => double.IsNaN(value)
    ? global::System.BitConverter.Int64BitsToDouble(0x7ff8000000000000) : value;
private static bool __sdf_float_nan(double value) => double.IsNaN(value);
private static bool __sdf_float_infinite(double value) => double.IsInfinity(value);
private static bool __sdf_float_finite(double value) => double.IsFinite(value);
private static bool __sdf_float_negative(double value) =>
    !double.IsNaN(value) && global::System.BitConverter.DoubleToInt64Bits(value) < 0;
private static double __sdf_float_to_integer(double value, double lower, double upper) {
    double truncated = global::System.Math.Truncate(value);
    if (!(truncated >= lower && truncated < upper))
        throw new global::System.OverflowException("floating conversion out of range");
    return truncated;
}
private static double __sdf_integer_float(global::System.Numerics.BigInteger value, int precision) {
    var magnitude = global::System.Numerics.BigInteger.Abs(value);
    int shift = global::System.Math.Max(0, (int)magnitude.GetBitLength() - precision);
    var significant = magnitude >> shift;
    if (shift > 0) {
        var discarded = magnitude - (significant << shift);
        var half = global::System.Numerics.BigInteger.One << (shift - 1);
        if (discarded > half || (discarded == half && !significant.IsEven)) significant++;
    }
    double rounded = global::System.Math.ScaleB((double)significant, shift);
    return value.Sign < 0 ? -rounded : rounded;
}

  private static ulong SdfBytes_len(byte[] value) => (ulong)value.LongLength;
  private static byte SdfBytes_read(byte[] value, ulong index) {
    if (index >= (ulong)value.LongLength) throw new global::System.IndexOutOfRangeException();
    return value[(int)index];
  }
  private static byte[] SdfBytes_copy(byte[] value) {
    global::System.ArgumentNullException.ThrowIfNull(value);
    return (byte[])value.Clone();
  }
  private static byte[] SdfBytes_slice(byte[] value, ulong offset, ulong length) {
    ulong size = (ulong)value.LongLength;
    if (offset > size || length > size - offset) throw new global::System.IndexOutOfRangeException();
    var result = new byte[(int)length];
    global::System.Array.Copy(value, (int)offset, result, 0, (int)length);
    return result;
  }
  private static byte[] SdfBytes_concat(byte[] left, byte[] right) {
    var result = new byte[checked(left.Length + right.Length)];
    global::System.Array.Copy(left, 0, result, 0, left.Length);
    global::System.Array.Copy(right, 0, result, left.Length, right.Length);
    return result;
  }
  private static bool SdfBytes_equal(byte[] left, byte[] right) {
    if (left.Length != right.Length) return false;
    for (int i = 0; i < left.Length; i++) if (left[i] != right[i]) return false;
    return true;
  }
  private static global::System.ArraySegment<byte> SdfBytes_allocate(ulong length) {
    if (length > __SdfMaxAllocationBytes || length > (ulong)global::System.Array.MaxLength)
      throw new global::System.ArgumentOutOfRangeException(nameof(length));
    return new global::System.ArraySegment<byte>(new byte[(int)length]);
  }
  private static ulong SdfBytes_buffer_len(global::System.ArraySegment<byte> value) => (ulong)value.Count;
  private static byte SdfBytes_buffer_read(ulong index, global::System.ArraySegment<byte> value) {
    if (index >= (ulong)value.Count) throw new global::System.IndexOutOfRangeException();
    return value[(int)index];
  }
  private static void SdfBytes_buffer_write(global::System.ArraySegment<byte> value, ulong index, byte item) {
    if (index >= (ulong)value.Count) throw new global::System.IndexOutOfRangeException();
    value[(int)index] = item;
  }
  private static global::System.ArraySegment<byte> SdfBytes_buffer_slice(
      global::System.ArraySegment<byte> value, ulong offset, ulong length) {
    ulong size = (ulong)value.Count;
    if (offset > size || length > size - offset) throw new global::System.IndexOutOfRangeException();
    return value.Slice((int)offset, (int)length);
  }
  private static byte[] SdfBytes_concat_buffer(byte[] left, global::System.ArraySegment<byte> right) {
    var result = new byte[checked(left.Length + right.Count)];
    global::System.Array.Copy(left, result, left.Length);
    if (right.Count != 0) global::System.Array.Copy(right.Array!, right.Offset, result, left.Length, right.Count);
    return result;
  }

  private static __SdfMaybe<T> SdfMaybe_copy<T>(__SdfMaybe<T> option, global::System.Func<T,T> copy) =>
    option.sdf_tag == 0 ? default : new __SdfMaybe<T>{sdf_tag = 1, sdf_payload = copy(option.sdf_payload)};
  private static bool SdfMaybe_equal<T>(__SdfMaybe<T> left, __SdfMaybe<T> right, global::System.Func<T,T,bool> same) =>
    left.sdf_tag == right.sdf_tag && (left.sdf_tag == 0 || same(left.sdf_payload, right.sdf_payload));
  public sealed class __SdfValueSlot<T> {
    private readonly global::System.Func<T> read;
    private readonly global::System.Action<T> write;
    public __SdfValueSlot(global::System.Func<T> read, global::System.Action<T> write) {
      this.read = read;
      this.write = write;
    }
    public T Value { get => read(); set => write(value); }
  }
  private static __SdfOutcome<T,E> SdfOutcome_copy<T,E>(__SdfOutcome<T,E> value,
      global::System.Func<T,T> good, global::System.Func<E,E> bad) => value.sdf_tag switch {
    1 => new __SdfOutcome<T,E>{sdf_tag = 1, sdf_success = good(value.sdf_success)},
    2 => new __SdfOutcome<T,E>{sdf_tag = 2, sdf_failure = bad(value.sdf_failure)},
    _ => throw new global::System.InvalidOperationException("invalid outcome tag")
  };
  private static bool SdfOutcome_equal<T,E>(__SdfOutcome<T,E> a, __SdfOutcome<T,E> b,
      global::System.Func<T,T,bool> good, global::System.Func<E,E,bool> bad) =>
    a.sdf_tag == b.sdf_tag && (a.sdf_tag == 1 ? good(a.sdf_success, b.sdf_success) :
      a.sdf_tag == 2 && bad(a.sdf_failure, b.sdf_failure));
  private abstract class __SdfControlTransfer : global::System.Exception {}
  private sealed class __SdfFunctionReturn<T> : __SdfControlTransfer {
    internal readonly object Token;
    internal readonly T Value;
    internal __SdfFunctionReturn(object token, T value) { Token = token; Value = value; }
  }
  private sealed class __SdfLoopTransfer : __SdfControlTransfer {
    internal readonly object Token;
    internal readonly bool Continuing;
    internal __SdfLoopTransfer(object token, bool continuing) { Token = token; Continuing = continuing; }
  }

  private const ulong __SdfMaxSequenceElements = 18446744073709551615UL;
  private const ulong __SdfMaxAllocationBytes = 18446744073709551615UL;
  private static ulong SdfSeq_len<T>(T[] items) => (ulong)items.LongLength;
  private static T SdfSeq_read<T>(T[] items, ulong index) {
    if (index >= (ulong)items.LongLength) throw new global::System.IndexOutOfRangeException();
    return items[(int)index];
  }
  private static __SdfMaybe<T> SdfSeq_optional<T>(T[] items, ulong index) =>
    index < (ulong)items.LongLength ? new __SdfMaybe<T>{sdf_tag = 1, sdf_payload = items[(int)index]} : default;
  private static T SdfSeq_or_else<T>(T[] items, ulong index, global::System.Func<T> otherwise) =>
    index < (ulong)items.LongLength ? items[(int)index] : otherwise();
  private static T[] SdfSeq_generate<T>(ulong count, global::System.Func<ulong,T> element) {
    if (count > (ulong)global::System.Array.MaxLength || count > __SdfMaxSequenceElements
        || count > __SdfMaxAllocationBytes / (ulong)global::System.IntPtr.Size)
        throw new global::System.OverflowException("sequence length out of range");
    var items = new T[(int)count];
    for (int i = 0; i < items.Length; i++) items[i] = element((ulong)i);
    return items;
  }
  private static T[] SdfSeq_copy<T>(T[] items, global::System.Func<T,T> copy) {
    var result = new T[items.Length];
    for (int i = 0; i < items.Length; i++) result[i] = copy(items[i]);
    return result;
  }
  private static bool SdfSeq_equal<T>(T[] left, T[] right, global::System.Func<T,T,bool> same) {
    if (left.Length != right.Length) return false;
    for (int i = 0; i < left.Length; i++) if (!same(left[i], right[i])) return false;
    return true;
  }
private static __SdfValueSlot<B> __sdf_project_slot<A,B>(__SdfValueSlot<A> slot,
    global::System.Func<A,B> read, global::System.Func<A,B,A> replace) {
    return new(() => read(slot.Value), value => slot.Value = replace(slot.Value, value));
}
private static T[] SdfSeq_replace<T>(T[] values, ulong index, T value) {
    if (index >= (ulong)values.Length) throw new global::System.IndexOutOfRangeException();
    var result = (T[])values.Clone();
    result[(int)index] = value;
    return result;
}

  private static bool @__sdf_nominal_equal_2(@__sdf_public_type_2 @sdf_left, @__sdf_public_type_2 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_2.@__sdf_nominal_equal_2(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_2 {
  public static bool @__sdf_nominal_equal_2(@__sdf_public_type_2 @sdf_left, @__sdf_public_type_2 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_0 == (@sdf_right).@__sdf_field_0) && ((@sdf_left).@__sdf_field_1 == (@sdf_right).@__sdf_field_1);
  }
  }
  private static bool @__sdf_nominal_equal_4(@__sdf_public_type_4 @sdf_left, @__sdf_public_type_4 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_4.@__sdf_nominal_equal_4(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_4 {
  public static bool @__sdf_nominal_equal_4(@__sdf_public_type_4 @sdf_left, @__sdf_public_type_4 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_3 == (@sdf_right).@__sdf_field_3);
  }
  }
  private static bool @__sdf_nominal_equal_7(@__sdf_public_type_7 @sdf_left, @__sdf_public_type_7 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_7.@__sdf_nominal_equal_7(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_7 {
  public static bool @__sdf_nominal_equal_7(@__sdf_public_type_7 @sdf_left, @__sdf_public_type_7 @sdf_right) {
    var sdf_first = @sdf_left;
    _ = sdf_first;
    var sdf_second = @sdf_right;
    _ = sdf_second;
switch ((sdf_first).sdf_tag) {
case 6: return (sdf_second).sdf_tag == 6 && __sdf_nominal_equal_2((sdf_first).sdf_variant_5, (sdf_second).sdf_variant_5);
case 7: return (sdf_second).sdf_tag == 7 && __sdf_nominal_equal_4((sdf_first).sdf_variant_6, (sdf_second).sdf_variant_6);
}
return false;
  }
  }
  private static bool @__sdf_nominal_equal_311(@__sdf_public_type_311 @sdf_left, @__sdf_public_type_311 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_311.@__sdf_nominal_equal_311(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_311 {
  public static bool @__sdf_nominal_equal_311(@__sdf_public_type_311 @sdf_left, @__sdf_public_type_311 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_312 == (@sdf_right).@__sdf_field_312) && ((@sdf_left).@__sdf_field_313 == (@sdf_right).@__sdf_field_313);
  }
  }
  private static bool @__sdf_nominal_equal_314(@__sdf_public_type_314 @sdf_left, @__sdf_public_type_314 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_314.@__sdf_nominal_equal_314(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_314 {
  public static bool @__sdf_nominal_equal_314(@__sdf_public_type_314 @sdf_left, @__sdf_public_type_314 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_315 == (@sdf_right).@__sdf_field_315) && SdfMaybe_equal((@sdf_left).@__sdf_field_316, (@sdf_right).@__sdf_field_316, (__sdf_a_0, __sdf_b_0) => {
    return (__sdf_a_0 == __sdf_b_0);
}) && SdfSeq_equal((@sdf_left).@__sdf_field_317, (@sdf_right).@__sdf_field_317, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_311(__sdf_a_0, __sdf_b_0);
});
  }
  }
  private static bool @__sdf_nominal_equal_318(@__sdf_public_type_318 @sdf_left, @__sdf_public_type_318 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_318.@__sdf_nominal_equal_318(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_318 {
  public static bool @__sdf_nominal_equal_318(@__sdf_public_type_318 @sdf_left, @__sdf_public_type_318 @sdf_right) {
    return true && __sdf_nominal_equal_690((@sdf_left).@__sdf_field_319, (@sdf_right).@__sdf_field_319) && SdfMaybe_equal((@sdf_left).@__sdf_field_320, (@sdf_right).@__sdf_field_320, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_314(__sdf_a_0, __sdf_b_0);
});
  }
  }
  private static bool @__sdf_nominal_equal_321(@__sdf_public_type_321 @sdf_left, @__sdf_public_type_321 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_321.@__sdf_nominal_equal_321(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_321 {
  public static bool @__sdf_nominal_equal_321(@__sdf_public_type_321 @sdf_left, @__sdf_public_type_321 @sdf_right) {
    return true && __sdf_nominal_equal_690((@sdf_left).@__sdf_field_322, (@sdf_right).@__sdf_field_322) && ((@sdf_left).@__sdf_field_323 == (@sdf_right).@__sdf_field_323);
  }
  }
  private static bool @__sdf_nominal_equal_324(@__sdf_public_type_324 @sdf_left, @__sdf_public_type_324 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_324.@__sdf_nominal_equal_324(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_324 {
  public static bool @__sdf_nominal_equal_324(@__sdf_public_type_324 @sdf_left, @__sdf_public_type_324 @sdf_right) {
    return true && __sdf_nominal_equal_314((@sdf_left).@__sdf_field_325, (@sdf_right).@__sdf_field_325) && SdfSeq_equal((@sdf_left).@__sdf_field_326, (@sdf_right).@__sdf_field_326, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_321(__sdf_a_0, __sdf_b_0);
});
  }
  }
  private static bool @__sdf_nominal_equal_327(@__sdf_public_type_327 @sdf_left, @__sdf_public_type_327 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_327.@__sdf_nominal_equal_327(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_327 {
  public static bool @__sdf_nominal_equal_327(@__sdf_public_type_327 @sdf_left, @__sdf_public_type_327 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_328 == (@sdf_right).@__sdf_field_328) && SdfMaybe_equal((@sdf_left).@__sdf_field_329, (@sdf_right).@__sdf_field_329, (__sdf_a_0, __sdf_b_0) => {
    return (__sdf_a_0 == __sdf_b_0);
}) && __sdf_nominal_equal_314((@sdf_left).@__sdf_field_330, (@sdf_right).@__sdf_field_330) && SdfMaybe_equal((@sdf_left).@__sdf_field_331, (@sdf_right).@__sdf_field_331, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_690(__sdf_a_0, __sdf_b_0);
}) && SdfSeq_equal((@sdf_left).@__sdf_field_332, (@sdf_right).@__sdf_field_332, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_318(__sdf_a_0, __sdf_b_0);
}) && SdfSeq_equal((@sdf_left).@__sdf_field_333, (@sdf_right).@__sdf_field_333, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_314(__sdf_a_0, __sdf_b_0);
}) && SdfSeq_equal((@sdf_left).@__sdf_field_334, (@sdf_right).@__sdf_field_334, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_324(__sdf_a_0, __sdf_b_0);
});
  }
  }
  private static bool @__sdf_nominal_equal_335(@__sdf_public_type_335 @sdf_left, @__sdf_public_type_335 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_335.@__sdf_nominal_equal_335(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_335 {
  public static bool @__sdf_nominal_equal_335(@__sdf_public_type_335 @sdf_left, @__sdf_public_type_335 @sdf_right) {
    return true && SdfSeq_equal((@sdf_left).@__sdf_field_336, (@sdf_right).@__sdf_field_336, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_327(__sdf_a_0, __sdf_b_0);
});
  }
  }
  private static bool @__sdf_nominal_equal_337(@__sdf_public_type_337 @sdf_left, @__sdf_public_type_337 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_337.@__sdf_nominal_equal_337(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_337 {
  public static bool @__sdf_nominal_equal_337(@__sdf_public_type_337 @sdf_left, @__sdf_public_type_337 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_338 == (@sdf_right).@__sdf_field_338) && SdfBytes_equal((@sdf_left).@__sdf_field_339, (@sdf_right).@__sdf_field_339);
  }
  }
  private static bool @__sdf_nominal_equal_340(@__sdf_public_type_340 @sdf_left, @__sdf_public_type_340 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_340.@__sdf_nominal_equal_340(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_340 {
  public static bool @__sdf_nominal_equal_340(@__sdf_public_type_340 @sdf_left, @__sdf_public_type_340 @sdf_right) {
    return true && __sdf_nominal_equal_690((@sdf_left).@__sdf_field_341, (@sdf_right).@__sdf_field_341) && SdfMaybe_equal((@sdf_left).@__sdf_field_342, (@sdf_right).@__sdf_field_342, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_690(__sdf_a_0, __sdf_b_0);
});
  }
  }
  private static bool @__sdf_nominal_equal_688(@__sdf_public_type_688 @sdf_left, @__sdf_public_type_688 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_688.@__sdf_nominal_equal_688(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_688 {
  public static bool @__sdf_nominal_equal_688(@__sdf_public_type_688 @sdf_left, @__sdf_public_type_688 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_705 == (@sdf_right).@__sdf_field_705) && ((@sdf_left).@__sdf_field_706 == (@sdf_right).@__sdf_field_706) && ((@sdf_left).@__sdf_field_707 == (@sdf_right).@__sdf_field_707);
  }
  }
  private static bool @__sdf_nominal_equal_689(@__sdf_public_type_689 @sdf_left, @__sdf_public_type_689 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_689.@__sdf_nominal_equal_689(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_689 {
  public static bool @__sdf_nominal_equal_689(@__sdf_public_type_689 @sdf_left, @__sdf_public_type_689 @sdf_right) {
    return true && __sdf_nominal_equal_688((@sdf_left).@__sdf_field_708, (@sdf_right).@__sdf_field_708) && ((@sdf_left).@__sdf_field_709 == (@sdf_right).@__sdf_field_709) && SdfSeq_equal((@sdf_left).@__sdf_field_710, (@sdf_right).@__sdf_field_710, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_690(__sdf_a_0, __sdf_b_0);
}) && SdfSeq_equal((@sdf_left).@__sdf_field_711, (@sdf_right).@__sdf_field_711, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_692(__sdf_a_0, __sdf_b_0);
});
  }
  }
  private static bool @__sdf_nominal_equal_690(@__sdf_public_type_690 @sdf_left, @__sdf_public_type_690 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_690.@__sdf_nominal_equal_690(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_690 {
  public static bool @__sdf_nominal_equal_690(@__sdf_public_type_690 @sdf_left, @__sdf_public_type_690 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_712 == (@sdf_right).@__sdf_field_712) && ((@sdf_left).@__sdf_field_713 == (@sdf_right).@__sdf_field_713) && ((@sdf_left).@__sdf_field_714 == (@sdf_right).@__sdf_field_714) && SdfMaybe_equal((@sdf_left).@__sdf_field_715, (@sdf_right).@__sdf_field_715, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_693(__sdf_a_0, __sdf_b_0);
}) && SdfBytes_equal((@sdf_left).@__sdf_field_716, (@sdf_right).@__sdf_field_716);
  }
  }
  private static bool @__sdf_nominal_equal_691(@__sdf_public_type_691 @sdf_left, @__sdf_public_type_691 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_691.@__sdf_nominal_equal_691(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_691 {
  public static bool @__sdf_nominal_equal_691(@__sdf_public_type_691 @sdf_left, @__sdf_public_type_691 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_717 == (@sdf_right).@__sdf_field_717) && ((@sdf_left).@__sdf_field_718 == (@sdf_right).@__sdf_field_718) && ((@sdf_left).@__sdf_field_719 == (@sdf_right).@__sdf_field_719);
  }
  }
  private static bool @__sdf_nominal_equal_692(@__sdf_public_type_692 @sdf_left, @__sdf_public_type_692 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_692.@__sdf_nominal_equal_692(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_692 {
  public static bool @__sdf_nominal_equal_692(@__sdf_public_type_692 @sdf_left, @__sdf_public_type_692 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_720 == (@sdf_right).@__sdf_field_720) && __sdf_nominal_equal_688((@sdf_left).@__sdf_field_721, (@sdf_right).@__sdf_field_721);
  }
  }
  private static bool @__sdf_nominal_equal_693(@__sdf_public_type_693 @sdf_left, @__sdf_public_type_693 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_693.@__sdf_nominal_equal_693(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_693 {
  public static bool @__sdf_nominal_equal_693(@__sdf_public_type_693 @sdf_left, @__sdf_public_type_693 @sdf_right) {
    return true && __sdf_nominal_equal_691((@sdf_left).@__sdf_field_722, (@sdf_right).@__sdf_field_722) && __sdf_nominal_equal_691((@sdf_left).@__sdf_field_723, (@sdf_right).@__sdf_field_723);
  }
  }


private static @__sdf_public_type_690 __sdf_public_in_690(global::@provenance.@Location value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new @__sdf_public_type_690 {
@__sdf_field_712 = __sdf_public_string(value.@Source),
@__sdf_field_713 = value.@Start,
@__sdf_field_714 = value.@End,
@__sdf_field_715 = __sdf_public_in_maybe(value.@Text, __sdf_item_0 => __sdf_public_in_693(__sdf_item_0)),
@__sdf_field_716 = __sdf_public_bytes(value.@Bytes),
};
}
private static global::@provenance.@Location __sdf_public_out_690(@__sdf_public_type_690 value) {
return new global::@provenance.@Location {
@Source = value.@__sdf_field_712,
@Start = value.@__sdf_field_713,
@End = value.@__sdf_field_714,
@Text = __sdf_public_out_maybe(value.@__sdf_field_715, __sdf_item_0 => __sdf_public_out_693(__sdf_item_0)),
@Bytes = __sdf_public_bytes(value.@__sdf_field_716),
};
}

private static @__sdf_public_type_693 __sdf_public_in_693(global::@provenance.@TextRange value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new @__sdf_public_type_693 {
@__sdf_field_722 = __sdf_public_in_691(value.@Start),
@__sdf_field_723 = __sdf_public_in_691(value.@End),
};
}
private static global::@provenance.@TextRange __sdf_public_out_693(@__sdf_public_type_693 value) {
return new global::@provenance.@TextRange {
@Start = __sdf_public_out_691(value.@__sdf_field_722),
@End = __sdf_public_out_691(value.@__sdf_field_723),
};
}

private static @__sdf_public_type_691 __sdf_public_in_691(global::@provenance.@Position value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new @__sdf_public_type_691 {
@__sdf_field_717 = value.@Offset,
@__sdf_field_718 = value.@Line,
@__sdf_field_719 = value.@Column,
};
}
private static global::@provenance.@Position __sdf_public_out_691(@__sdf_public_type_691 value) {
return new global::@provenance.@Position {
@Offset = value.@__sdf_field_717,
@Line = value.@__sdf_field_718,
@Column = value.@__sdf_field_719,
};
}


  private static readonly global::System.Text.UTF8Encoding SdfStrictUtf8 = new(false, true);
  private static int SdfUtf8InvalidOffset(byte[] value) {
    global::System.ReadOnlySpan<byte> bytes = value;
    for (int offset = 0; offset < bytes.Length;) {
      if (global::System.Text.Rune.DecodeFromUtf8(bytes.Slice(offset), out _, out int consumed)
          != global::System.Buffers.OperationStatus.Done) return offset;
      offset += consumed;
    }
    return -1;
  }
  private static ulong SdfUtf8Length(string value) {
    ulong length = 0;
    foreach (var scalar in value.EnumerateRunes()) length += (ulong)scalar.Utf8SequenceLength;
    return length;
  }
  private static __SdfOutcome<string, @__sdf_public_type_7> @__sdf_public_fn_13(byte[] @source, ulong @maximum) => __SdfFunctionBody___sdf_public_fn_13.@__sdf_public_fn_13(@source, @maximum);
  private static class __SdfFunctionBody___sdf_public_fn_13 {
  public static __SdfOutcome<string, @__sdf_public_type_7> @__sdf_public_fn_13(byte[] @source, ulong @maximum) {
    var __sdf_utf8_byte_count = (ulong)@source.Length;
    _ = __sdf_utf8_byte_count;
    if (__sdf_utf8_byte_count > @maximum) {
    return new __SdfOutcome<string, @__sdf_public_type_7>{sdf_tag = 2, sdf_failure = new @__sdf_public_type_7{sdf_tag = 6, sdf_variant_5 = new @__sdf_public_type_2{@__sdf_field_0 = __sdf_utf8_byte_count, @__sdf_field_1 = @maximum}}};
    }
    int __sdf_utf8_at = SdfUtf8InvalidOffset(@source);
    if (__sdf_utf8_at >= 0) {
    return new __SdfOutcome<string, @__sdf_public_type_7>{sdf_tag = 2, sdf_failure = new @__sdf_public_type_7{sdf_tag = 7, sdf_variant_6 = new @__sdf_public_type_4{@__sdf_field_3 = (ulong)__sdf_utf8_at}}};
    }
    return new __SdfOutcome<string, @__sdf_public_type_7>{sdf_tag = 1, sdf_success = SdfStrictUtf8.GetString(@source)};
  }
  }
  private static __SdfOutcome<byte[], @__sdf_public_type_7> @__sdf_public_fn_16(string @source, ulong @maximum) => __SdfFunctionBody___sdf_public_fn_16.@__sdf_public_fn_16(@source, @maximum);
  private static class __SdfFunctionBody___sdf_public_fn_16 {
  public static __SdfOutcome<byte[], @__sdf_public_type_7> @__sdf_public_fn_16(string @source, ulong @maximum) {
    SdfValidateString(@source);
    var __sdf_utf8_byte_count = SdfUtf8Length(@source);
    _ = __sdf_utf8_byte_count;
    if (__sdf_utf8_byte_count > @maximum) {
    return new __SdfOutcome<byte[], @__sdf_public_type_7>{sdf_tag = 2, sdf_failure = new @__sdf_public_type_7{sdf_tag = 6, sdf_variant_5 = new @__sdf_public_type_2{@__sdf_field_0 = __sdf_utf8_byte_count, @__sdf_field_1 = @maximum}}};
    }
    return new __SdfOutcome<byte[], @__sdf_public_type_7>{sdf_tag = 1, sdf_success = SdfStrictUtf8.GetBytes(@source)};
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_343(string @prefix, string @text) => __SdfFunctionBody___sdf_public_fn_343.@__sdf_public_fn_343(@prefix, @text);
  private static class __SdfFunctionBody___sdf_public_fn_343 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_343(string @prefix, string @text) {
    SdfValidateString(@prefix);
    SdfValidateString(@text);
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_22 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_368(@prefix);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_20 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_20;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_20;
}))();
}
case 2: {
    var @__sdf_local_21 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_21;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_21;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_22;
    var @__sdf_local_25 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_23 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_368(@text);
}))();
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var @__sdf_local_23 = SdfBytes_copy((__sdf_match_23).sdf_success);
    _ = @__sdf_local_23;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_23;
}))();
}
case 2: {
    var @__sdf_local_24 = (__sdf_match_23).sdf_failure;
    _ = @__sdf_local_24;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_24;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_25;
    return ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 1, sdf_success = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_379 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_22;
}))();
    _ = @__sdf_local_379;
    var @__sdf_local_380 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_25;
}))();
    _ = @__sdf_local_380;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_379, @__sdf_local_380};
}))())};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_344(@__sdf_public_type_690 @location, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_344.@__sdf_public_fn_344(@location, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_344 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_344(@__sdf_public_type_690 @location, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_30 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<@__sdf_public_type_340, string>>)(() => {
    return @__sdf_public_fn_377(@location, @sources);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_28 = (__sdf_match_2).sdf_success;
    _ = @__sdf_local_28;
    return ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_28;
}))();
}
case 2: {
    var @__sdf_local_29 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_29;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_29;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_30;
    var @__sdf_local_33 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_23 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_24_0 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "  --> ";
}))();
    _ = __sdf_arg_24_0;
    return @__sdf_public_fn_343(__sdf_arg_24_0, ((@__sdf_local_30).@__sdf_field_341).@__sdf_field_712);
}))();
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var @__sdf_local_31 = SdfBytes_copy((__sdf_match_23).sdf_success);
    _ = @__sdf_local_31;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_31;
}))();
}
case 2: {
    var @__sdf_local_32 = (__sdf_match_23).sdf_failure;
    _ = @__sdf_local_32;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_32;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_33;
    var @__sdf_local_39 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_49 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_693>>)(() => {
    var @__sdf_local_382 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    var @__sdf_local_381 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_30;
}))();
    _ = @__sdf_local_381;
    _ = default(SdfUnitValue);
    return (@__sdf_local_381).@__sdf_field_341;
}))();
    _ = @__sdf_local_382;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_382).@__sdf_field_715, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = __sdf_match_49;
switch ((__sdf_match_49).sdf_tag) {
case 1: {
    var @__sdf_local_34 = (__sdf_match_49).sdf_payload;
    _ = @__sdf_local_34;
    var @__sdf_local_35 = ((global::System.Func<@__sdf_public_type_691>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_691>)(() => {
    var @__sdf_local_383 = ((global::System.Func<@__sdf_public_type_693>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_34;
}))();
    _ = @__sdf_local_383;
    _ = default(SdfUnitValue);
    return (@__sdf_local_383).@__sdf_field_722;
}))();
}))();
    _ = @__sdf_local_35;
    return @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_384 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)58);
}))()};
    _ = @__sdf_local_384;
    var @__sdf_local_385 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_371((@__sdf_local_35).@__sdf_field_718);
}))();
    _ = @__sdf_local_385;
    var @__sdf_local_386 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)58);
}))()};
    _ = @__sdf_local_386;
    var @__sdf_local_387 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_371((@__sdf_local_35).@__sdf_field_719);
}))();
    _ = @__sdf_local_387;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_384, @__sdf_local_385, @__sdf_local_386, @__sdf_local_387};
}))());
}
case 0: {
    var @__sdf_local_38 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_117 = @__sdf_public_fn_368(((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return ":bytes ";
}))());
    _ = __sdf_match_117;
switch ((__sdf_match_117).sdf_tag) {
case 1: {
    var @__sdf_local_36 = SdfBytes_copy((__sdf_match_117).sdf_success);
    _ = @__sdf_local_36;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_36;
}))();
}
case 2: {
    var @__sdf_local_37 = (__sdf_match_117).sdf_failure;
    _ = @__sdf_local_37;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_37;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_38;
    return @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_388 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_38;
}))();
    _ = @__sdf_local_388;
    var @__sdf_local_389 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_371(((@__sdf_local_30).@__sdf_field_341).@__sdf_field_713);
}))();
    _ = @__sdf_local_389;
    var @__sdf_local_390 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)46);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)46);
}))()};
    _ = @__sdf_local_390;
    var @__sdf_local_391 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_371(((@__sdf_local_30).@__sdf_field_341).@__sdf_field_714);
}))();
    _ = @__sdf_local_391;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_388, @__sdf_local_389, @__sdf_local_390, @__sdf_local_391};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_39;
    var @__sdf_local_41 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_175 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    var @__sdf_local_392 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_30;
}))();
    _ = @__sdf_local_392;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_392).@__sdf_field_342, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = __sdf_match_175;
switch ((__sdf_match_175).sdf_tag) {
case 1: {
    var @__sdf_local_40 = (__sdf_match_175).sdf_payload;
    _ = @__sdf_local_40;
    return @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_394 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)10);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)32);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)32);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)124);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)32);
}))()};
    _ = @__sdf_local_394;
    var @__sdf_local_395 = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_393 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_40;
}))();
    _ = @__sdf_local_393;
    _ = default(SdfUnitValue);
    return SdfBytes_copy((@__sdf_local_393).@__sdf_field_716);
}))();
    _ = @__sdf_local_395;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_394, @__sdf_local_395};
}))());
}
case 0: {
    return new byte[]{};
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_41;
    return ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 1, sdf_success = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_396 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_33;
}))();
    _ = @__sdf_local_396;
    var @__sdf_local_397 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_39;
}))();
    _ = @__sdf_local_397;
    var @__sdf_local_398 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_41;
}))();
    _ = @__sdf_local_398;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_396, @__sdf_local_397, @__sdf_local_398};
}))())};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_345(@__sdf_public_type_327 @diagnostic, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_345.@__sdf_public_fn_345(@diagnostic, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_345 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_345(@__sdf_public_type_327 @diagnostic, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_46 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_368((@diagnostic).@__sdf_field_328);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_44 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_44;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_44;
}))();
}
case 2: {
    var @__sdf_local_45 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_45;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_45;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_46;
    var @__sdf_local_51 = ((global::System.Func<byte[]>)(() => {
    byte[] @__sdf_local_403 = default!;
    _ = @__sdf_local_403;
    {
    __SdfMaybe<string> @__sdf_scoped_402 = (@diagnostic).@__sdf_field_329;
    _ = @__sdf_scoped_402;
    @__sdf_local_403 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_29 = @__sdf_scoped_402;
    _ = __sdf_match_29;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    string @__sdf_scoped_47 = (__sdf_match_29).sdf_payload;
    _ = @__sdf_scoped_47;
    var @__sdf_local_50 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_33 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_368(@__sdf_scoped_47);
}))();
    _ = __sdf_match_33;
switch ((__sdf_match_33).sdf_tag) {
case 1: {
    var @__sdf_local_48 = SdfBytes_copy((__sdf_match_33).sdf_success);
    _ = @__sdf_local_48;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_48;
}))();
}
case 2: {
    var @__sdf_local_49 = (__sdf_match_33).sdf_failure;
    _ = @__sdf_local_49;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_49;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_50;
    return @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_399 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)91);
}))()};
    _ = @__sdf_local_399;
    var @__sdf_local_400 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_50;
}))();
    _ = @__sdf_local_400;
    var @__sdf_local_401 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)93);
}))()};
    _ = @__sdf_local_401;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_399, @__sdf_local_400, @__sdf_local_401};
}))());
}
case 0: {
    return new byte[]{};
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    }
    return @__sdf_local_403;
}))();
    _ = @__sdf_local_51;
    var @__sdf_local_54 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_86 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_87_0 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return ": ";
}))();
    _ = __sdf_arg_87_0;
    return @__sdf_public_fn_343(__sdf_arg_87_0, ((@diagnostic).@__sdf_field_330).@__sdf_field_315);
}))();
    _ = __sdf_match_86;
switch ((__sdf_match_86).sdf_tag) {
case 1: {
    var @__sdf_local_52 = SdfBytes_copy((__sdf_match_86).sdf_success);
    _ = @__sdf_local_52;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_52;
}))();
}
case 2: {
    var @__sdf_local_53 = (__sdf_match_86).sdf_failure;
    _ = @__sdf_local_53;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_53;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_54;
    var @__sdf_local_55 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_404 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_46;
}))();
    _ = @__sdf_local_404;
    var @__sdf_local_405 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_51;
}))();
    _ = @__sdf_local_405;
    var @__sdf_local_406 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_54;
}))();
    _ = @__sdf_local_406;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_404, @__sdf_local_405, @__sdf_local_406};
}))());
    _ = @__sdf_local_55;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    {
    __SdfMaybe<@__sdf_public_type_690> @__sdf_scoped_461 = (@diagnostic).@__sdf_field_331;
    _ = @__sdf_scoped_461;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    var __sdf_match_145 = @__sdf_scoped_461;
    _ = __sdf_match_145;
switch ((__sdf_match_145).sdf_tag) {
case 1: {
    @__sdf_public_type_690 @__sdf_scoped_56 = (__sdf_match_145).sdf_payload;
    _ = @__sdf_scoped_56;
    {
    var @__sdf_local_59 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_151 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_344(@__sdf_scoped_56, @sources);
}))();
    _ = __sdf_match_151;
switch ((__sdf_match_151).sdf_tag) {
case 1: {
    var @__sdf_local_57 = SdfBytes_copy((__sdf_match_151).sdf_success);
    _ = @__sdf_local_57;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_57;
}))();
}
case 2: {
    var @__sdf_local_58 = (__sdf_match_151).sdf_failure;
    _ = @__sdf_local_58;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_58;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_59;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_410 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_407 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_407;
    var @__sdf_local_408 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)10);
}))()};
    _ = @__sdf_local_408;
    var @__sdf_local_409 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_59;
}))();
    _ = @__sdf_local_409;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_407, @__sdf_local_408, @__sdf_local_409};
}))());
    _ = @__sdf_local_410;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_410;
    return @__sdf_local_55;
}))();
    }
    foreach (var __sdf_each_60 in ((global::System.Func<@__sdf_public_type_318[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@diagnostic).@__sdf_field_332, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_60 = __sdf_each_60;
    _ = @__sdf_local_60;
    var @__sdf_local_63 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_217 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_344((@__sdf_local_60).@__sdf_field_319, @sources);
}))();
    _ = __sdf_match_217;
switch ((__sdf_match_217).sdf_tag) {
case 1: {
    var @__sdf_local_61 = SdfBytes_copy((__sdf_match_217).sdf_success);
    _ = @__sdf_local_61;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_61;
}))();
}
case 2: {
    var @__sdf_local_62 = (__sdf_match_217).sdf_failure;
    _ = @__sdf_local_62;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_62;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_63;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_415 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_412 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_412;
    var @__sdf_local_413 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)10);
}))()};
    _ = @__sdf_local_413;
    var @__sdf_local_414 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_63;
}))();
    _ = @__sdf_local_414;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_412, @__sdf_local_413, @__sdf_local_414};
}))());
    _ = @__sdf_local_415;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_415;
    return @__sdf_local_55;
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    var __sdf_match_275 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_314>>)(() => {
    var @__sdf_local_416 = ((global::System.Func<@__sdf_public_type_318>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_60;
}))();
    _ = @__sdf_local_416;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_416).@__sdf_field_320, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = __sdf_match_275;
switch ((__sdf_match_275).sdf_tag) {
case 1: {
    var @__sdf_local_64 = (__sdf_match_275).sdf_payload;
    _ = @__sdf_local_64;
    {
    var @__sdf_local_67 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_292 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_293_0 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "\U0000000a  = ";
}))();
    _ = __sdf_arg_293_0;
    return @__sdf_public_fn_343(__sdf_arg_293_0, (@__sdf_local_64).@__sdf_field_315);
}))();
    _ = __sdf_match_292;
switch ((__sdf_match_292).sdf_tag) {
case 1: {
    var @__sdf_local_65 = SdfBytes_copy((__sdf_match_292).sdf_success);
    _ = @__sdf_local_65;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_65;
}))();
}
case 2: {
    var @__sdf_local_66 = (__sdf_match_292).sdf_failure;
    _ = @__sdf_local_66;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_66;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_67;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_419 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_417 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_417;
    var @__sdf_local_418 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_67;
}))();
    _ = @__sdf_local_418;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_417, @__sdf_local_418};
}))());
    _ = @__sdf_local_419;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_419;
    return @__sdf_local_55;
}))();
    }
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
case 0: {
    {
    }
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    }
    foreach (var __sdf_each_68 in ((global::System.Func<@__sdf_public_type_314[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@diagnostic).@__sdf_field_333, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_68 = __sdf_each_68;
    _ = @__sdf_local_68;
    var @__sdf_local_71 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_368 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_369_0 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "\U0000000a  = note: ";
}))();
    _ = __sdf_arg_369_0;
    return @__sdf_public_fn_343(__sdf_arg_369_0, (@__sdf_local_68).@__sdf_field_315);
}))();
    _ = __sdf_match_368;
switch ((__sdf_match_368).sdf_tag) {
case 1: {
    var @__sdf_local_69 = SdfBytes_copy((__sdf_match_368).sdf_success);
    _ = @__sdf_local_69;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_69;
}))();
}
case 2: {
    var @__sdf_local_70 = (__sdf_match_368).sdf_failure;
    _ = @__sdf_local_70;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_70;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_71;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_423 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_421 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_421;
    var @__sdf_local_422 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_71;
}))();
    _ = @__sdf_local_422;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_421, @__sdf_local_422};
}))());
    _ = @__sdf_local_423;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_423;
    return @__sdf_local_55;
}))();
    }
    foreach (var __sdf_each_72 in ((global::System.Func<@__sdf_public_type_324[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@diagnostic).@__sdf_field_334, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_72 = __sdf_each_72;
    _ = @__sdf_local_72;
    var @__sdf_local_75 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_431 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_432_0 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "\U0000000a  = help: ";
}))();
    _ = __sdf_arg_432_0;
    return @__sdf_public_fn_343(__sdf_arg_432_0, ((@__sdf_local_72).@__sdf_field_325).@__sdf_field_315);
}))();
    _ = __sdf_match_431;
switch ((__sdf_match_431).sdf_tag) {
case 1: {
    var @__sdf_local_73 = SdfBytes_copy((__sdf_match_431).sdf_success);
    _ = @__sdf_local_73;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_73;
}))();
}
case 2: {
    var @__sdf_local_74 = (__sdf_match_431).sdf_failure;
    _ = @__sdf_local_74;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_74;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_75;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_427 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_425 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_425;
    var @__sdf_local_426 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_75;
}))();
    _ = @__sdf_local_426;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_425, @__sdf_local_426};
}))());
    _ = @__sdf_local_427;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_427;
    return @__sdf_local_55;
}))();
    foreach (var __sdf_each_76 in ((global::System.Func<@__sdf_public_type_321[]>)(() => {
    var @__sdf_local_428 = ((global::System.Func<@__sdf_public_type_324>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_72;
}))();
    _ = @__sdf_local_428;
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@__sdf_local_428).@__sdf_field_326, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_76 = __sdf_each_76;
    _ = @__sdf_local_76;
    var @__sdf_local_79 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_500 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_344((@__sdf_local_76).@__sdf_field_322, @sources);
}))();
    _ = __sdf_match_500;
switch ((__sdf_match_500).sdf_tag) {
case 1: {
    var @__sdf_local_77 = SdfBytes_copy((__sdf_match_500).sdf_success);
    _ = @__sdf_local_77;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_77;
}))();
}
case 2: {
    var @__sdf_local_78 = (__sdf_match_500).sdf_failure;
    _ = @__sdf_local_78;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_78;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_79;
    var @__sdf_local_82 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_521 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373((@__sdf_local_76).@__sdf_field_323);
}))();
    _ = __sdf_match_521;
switch ((__sdf_match_521).sdf_tag) {
case 1: {
    var @__sdf_local_80 = SdfBytes_copy((__sdf_match_521).sdf_success);
    _ = @__sdf_local_80;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_80;
}))();
}
case 2: {
    var @__sdf_local_81 = (__sdf_match_521).sdf_failure;
    _ = @__sdf_local_81;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_81;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_82;
    var @__sdf_local_85 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_542 = @__sdf_public_fn_368(((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "\U0000000a  = replacement: ";
}))());
    _ = __sdf_match_542;
switch ((__sdf_match_542).sdf_tag) {
case 1: {
    var @__sdf_local_83 = SdfBytes_copy((__sdf_match_542).sdf_success);
    _ = @__sdf_local_83;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_83;
}))();
}
case 2: {
    var @__sdf_local_84 = (__sdf_match_542).sdf_failure;
    _ = @__sdf_local_84;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_84;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_85;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_435 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_430 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_430;
    var @__sdf_local_431 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)10);
}))()};
    _ = @__sdf_local_431;
    var @__sdf_local_432 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_79;
}))();
    _ = @__sdf_local_432;
    var @__sdf_local_433 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_85;
}))();
    _ = @__sdf_local_433;
    var @__sdf_local_434 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_82;
}))();
    _ = @__sdf_local_434;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_430, @__sdf_local_431, @__sdf_local_432, @__sdf_local_433, @__sdf_local_434};
}))());
    _ = @__sdf_local_435;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_435;
    return @__sdf_local_55;
}))();
    }
    }
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 1, sdf_success = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))()};
}))());
}
case 0: {
    {
    }
    foreach (var __sdf_each_86 in ((global::System.Func<@__sdf_public_type_318[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@diagnostic).@__sdf_field_332, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_86 = __sdf_each_86;
    _ = @__sdf_local_86;
    var @__sdf_local_89 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_641 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_344((@__sdf_local_86).@__sdf_field_319, @sources);
}))();
    _ = __sdf_match_641;
switch ((__sdf_match_641).sdf_tag) {
case 1: {
    var @__sdf_local_87 = SdfBytes_copy((__sdf_match_641).sdf_success);
    _ = @__sdf_local_87;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_87;
}))();
}
case 2: {
    var @__sdf_local_88 = (__sdf_match_641).sdf_failure;
    _ = @__sdf_local_88;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_88;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_89;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_440 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_437 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_437;
    var @__sdf_local_438 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)10);
}))()};
    _ = @__sdf_local_438;
    var @__sdf_local_439 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_89;
}))();
    _ = @__sdf_local_439;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_437, @__sdf_local_438, @__sdf_local_439};
}))());
    _ = @__sdf_local_440;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_440;
    return @__sdf_local_55;
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    var __sdf_match_699 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_314>>)(() => {
    var @__sdf_local_441 = ((global::System.Func<@__sdf_public_type_318>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_86;
}))();
    _ = @__sdf_local_441;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_441).@__sdf_field_320, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = __sdf_match_699;
switch ((__sdf_match_699).sdf_tag) {
case 1: {
    var @__sdf_local_90 = (__sdf_match_699).sdf_payload;
    _ = @__sdf_local_90;
    {
    var @__sdf_local_93 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_716 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_717_0 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "\U0000000a  = ";
}))();
    _ = __sdf_arg_717_0;
    return @__sdf_public_fn_343(__sdf_arg_717_0, (@__sdf_local_90).@__sdf_field_315);
}))();
    _ = __sdf_match_716;
switch ((__sdf_match_716).sdf_tag) {
case 1: {
    var @__sdf_local_91 = SdfBytes_copy((__sdf_match_716).sdf_success);
    _ = @__sdf_local_91;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_91;
}))();
}
case 2: {
    var @__sdf_local_92 = (__sdf_match_716).sdf_failure;
    _ = @__sdf_local_92;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_92;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_93;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_444 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_442 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_442;
    var @__sdf_local_443 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_93;
}))();
    _ = @__sdf_local_443;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_442, @__sdf_local_443};
}))());
    _ = @__sdf_local_444;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_444;
    return @__sdf_local_55;
}))();
    }
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
case 0: {
    {
    }
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    }
    foreach (var __sdf_each_94 in ((global::System.Func<@__sdf_public_type_314[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@diagnostic).@__sdf_field_333, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_94 = __sdf_each_94;
    _ = @__sdf_local_94;
    var @__sdf_local_97 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_792 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_793_0 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "\U0000000a  = note: ";
}))();
    _ = __sdf_arg_793_0;
    return @__sdf_public_fn_343(__sdf_arg_793_0, (@__sdf_local_94).@__sdf_field_315);
}))();
    _ = __sdf_match_792;
switch ((__sdf_match_792).sdf_tag) {
case 1: {
    var @__sdf_local_95 = SdfBytes_copy((__sdf_match_792).sdf_success);
    _ = @__sdf_local_95;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_95;
}))();
}
case 2: {
    var @__sdf_local_96 = (__sdf_match_792).sdf_failure;
    _ = @__sdf_local_96;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_96;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_97;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_448 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_446 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_446;
    var @__sdf_local_447 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_97;
}))();
    _ = @__sdf_local_447;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_446, @__sdf_local_447};
}))());
    _ = @__sdf_local_448;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_448;
    return @__sdf_local_55;
}))();
    }
    foreach (var __sdf_each_98 in ((global::System.Func<@__sdf_public_type_324[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@diagnostic).@__sdf_field_334, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_98 = __sdf_each_98;
    _ = @__sdf_local_98;
    var @__sdf_local_101 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_855 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_856_0 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "\U0000000a  = help: ";
}))();
    _ = __sdf_arg_856_0;
    return @__sdf_public_fn_343(__sdf_arg_856_0, ((@__sdf_local_98).@__sdf_field_325).@__sdf_field_315);
}))();
    _ = __sdf_match_855;
switch ((__sdf_match_855).sdf_tag) {
case 1: {
    var @__sdf_local_99 = SdfBytes_copy((__sdf_match_855).sdf_success);
    _ = @__sdf_local_99;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_99;
}))();
}
case 2: {
    var @__sdf_local_100 = (__sdf_match_855).sdf_failure;
    _ = @__sdf_local_100;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_100;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_101;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_452 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_450 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_450;
    var @__sdf_local_451 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_101;
}))();
    _ = @__sdf_local_451;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_450, @__sdf_local_451};
}))());
    _ = @__sdf_local_452;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_452;
    return @__sdf_local_55;
}))();
    foreach (var __sdf_each_102 in ((global::System.Func<@__sdf_public_type_321[]>)(() => {
    var @__sdf_local_453 = ((global::System.Func<@__sdf_public_type_324>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_98;
}))();
    _ = @__sdf_local_453;
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@__sdf_local_453).@__sdf_field_326, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_102 = __sdf_each_102;
    _ = @__sdf_local_102;
    var @__sdf_local_105 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_924 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_344((@__sdf_local_102).@__sdf_field_322, @sources);
}))();
    _ = __sdf_match_924;
switch ((__sdf_match_924).sdf_tag) {
case 1: {
    var @__sdf_local_103 = SdfBytes_copy((__sdf_match_924).sdf_success);
    _ = @__sdf_local_103;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_103;
}))();
}
case 2: {
    var @__sdf_local_104 = (__sdf_match_924).sdf_failure;
    _ = @__sdf_local_104;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_104;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_105;
    var @__sdf_local_108 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_945 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373((@__sdf_local_102).@__sdf_field_323);
}))();
    _ = __sdf_match_945;
switch ((__sdf_match_945).sdf_tag) {
case 1: {
    var @__sdf_local_106 = SdfBytes_copy((__sdf_match_945).sdf_success);
    _ = @__sdf_local_106;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_106;
}))();
}
case 2: {
    var @__sdf_local_107 = (__sdf_match_945).sdf_failure;
    _ = @__sdf_local_107;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_107;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_108;
    var @__sdf_local_111 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_966 = @__sdf_public_fn_368(((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "\U0000000a  = replacement: ";
}))());
    _ = __sdf_match_966;
switch ((__sdf_match_966).sdf_tag) {
case 1: {
    var @__sdf_local_109 = SdfBytes_copy((__sdf_match_966).sdf_success);
    _ = @__sdf_local_109;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_109;
}))();
}
case 2: {
    var @__sdf_local_110 = (__sdf_match_966).sdf_failure;
    _ = @__sdf_local_110;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_110;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_111;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_460 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_455 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_455;
    var @__sdf_local_456 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)10);
}))()};
    _ = @__sdf_local_456;
    var @__sdf_local_457 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_105;
}))();
    _ = @__sdf_local_457;
    var @__sdf_local_458 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_111;
}))();
    _ = @__sdf_local_458;
    var @__sdf_local_459 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_108;
}))();
    _ = @__sdf_local_459;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_455, @__sdf_local_456, @__sdf_local_457, @__sdf_local_458, @__sdf_local_459};
}))());
    _ = @__sdf_local_460;
    _ = default(SdfUnitValue);
    @__sdf_local_55 = @__sdf_local_460;
    return @__sdf_local_55;
}))();
    }
    }
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 1, sdf_success = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    throw new global::System.InvalidOperationException("unreachable transfer");
    }
}))();
    throw new global::System.InvalidOperationException("unreachable transfer");
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_346(@__sdf_public_type_335 @report, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_346.@__sdf_public_fn_346(@report, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_346 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_346(@__sdf_public_type_335 @report, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_114 = new byte[]{};
    _ = @__sdf_local_114;
    var @__sdf_local_115 = ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))();
    _ = @__sdf_local_115;
    foreach (var __sdf_each_116 in ((global::System.Func<@__sdf_public_type_327[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@report).@__sdf_field_336, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_116 = __sdf_each_116;
    _ = @__sdf_local_116;
    var @__sdf_local_119 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_18 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_345(@__sdf_local_116, @sources);
}))();
    _ = __sdf_match_18;
switch ((__sdf_match_18).sdf_tag) {
case 1: {
    var @__sdf_local_117 = SdfBytes_copy((__sdf_match_18).sdf_success);
    _ = @__sdf_local_117;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_117;
}))();
}
case 2: {
    var @__sdf_local_118 = (__sdf_match_18).sdf_failure;
    _ = @__sdf_local_118;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_118;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_119;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_466 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_463 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_114;
}))();
    _ = @__sdf_local_463;
    var @__sdf_local_464 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
var __sdf_condition_56 = ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_115;
}))();
if (__sdf_condition_56) {
    return new byte[]{};
} else {
    return new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)10);
}))()};
}
}))();
}))();
    _ = @__sdf_local_464;
    var @__sdf_local_465 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_119;
}))();
    _ = @__sdf_local_465;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_463, @__sdf_local_464, @__sdf_local_465};
}))());
    _ = @__sdf_local_466;
    _ = default(SdfUnitValue);
    @__sdf_local_114 = @__sdf_local_466;
    return @__sdf_local_114;
}))();
    _ = ((global::System.Func<bool>)(() => {
    var @__sdf_local_467 = ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
    _ = @__sdf_local_467;
    _ = default(SdfUnitValue);
    @__sdf_local_115 = @__sdf_local_467;
    return @__sdf_local_115;
}))();
    }
    return ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 1, sdf_success = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_114;
}))()};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static byte[] @__sdf_public_fn_347() => __SdfFunctionBody___sdf_public_fn_347.@__sdf_public_fn_347();
  private static class __SdfFunctionBody___sdf_public_fn_347 {
  public static byte[] @__sdf_public_fn_347() {
    return new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)110);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)117);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)108);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)108);
}))()};
  }
  }
  private static byte[] @__sdf_public_fn_348(byte[][] @items) => __SdfFunctionBody___sdf_public_fn_348.@__sdf_public_fn_348(@items);
  private static class __SdfFunctionBody___sdf_public_fn_348 {
  public static byte[] @__sdf_public_fn_348(byte[][] @items) {
    var @__sdf_local_121 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)91);
}))()};
    _ = @__sdf_local_121;
    var @__sdf_local_122 = ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))();
    _ = @__sdf_local_122;
    foreach (var __sdf_each_123 in ((global::System.Func<byte[][]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@items, (__sdf_copy_0) => {
    return SdfBytes_copy(__sdf_copy_0);
});
}))()) {
    var @__sdf_local_123 = SdfBytes_copy(__sdf_each_123);
    _ = @__sdf_local_123;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_472 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_469 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_121;
}))();
    _ = @__sdf_local_469;
    var @__sdf_local_470 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
var __sdf_condition_39 = ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_122;
}))();
if (__sdf_condition_39) {
    return new byte[]{};
} else {
    return new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)44);
}))()};
}
}))();
}))();
    _ = @__sdf_local_470;
    var @__sdf_local_471 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_123;
}))();
    _ = @__sdf_local_471;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_469, @__sdf_local_470, @__sdf_local_471};
}))());
    _ = @__sdf_local_472;
    _ = default(SdfUnitValue);
    @__sdf_local_121 = @__sdf_local_472;
    return @__sdf_local_121;
}))();
    _ = ((global::System.Func<bool>)(() => {
    var @__sdf_local_473 = ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
    _ = @__sdf_local_473;
    _ = default(SdfUnitValue);
    @__sdf_local_122 = @__sdf_local_473;
    return @__sdf_local_122;
}))();
    }
    return @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_474 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_121;
}))();
    _ = @__sdf_local_474;
    var @__sdf_local_475 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)93);
}))()};
    _ = @__sdf_local_475;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_474, @__sdf_local_475};
}))());
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_349(string[] @names, byte[][] @values) => __SdfFunctionBody___sdf_public_fn_349.@__sdf_public_fn_349(@names, @values);
  private static class __SdfFunctionBody___sdf_public_fn_349 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_349(string[] @names, byte[][] @values) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_126 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)123);
}))()};
    _ = @__sdf_local_126;
    {
    var @__sdf_local_127 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_127;
    while (SdfLoopCondition(((global::System.Func<bool>)(() => {
    var @__sdf_local_477 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_127;
}))();
    _ = @__sdf_local_477;
    var @__sdf_local_478 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@names);
}))();
    _ = @__sdf_local_478;
    _ = default(SdfUnitValue);
    return (@__sdf_local_477 < @__sdf_local_478);
}))())) {
    var @__sdf_local_130 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_36 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_37_0_0 = ((global::System.Func<ulong, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_127;
}))());
    _ = __sdf_arg_37_0_0;
    _ = SdfSeq_read(@names, __sdf_arg_37_0_0);
    return @__sdf_public_fn_373(SdfSeq_read(@names, __sdf_arg_37_0_0));
}))();
    _ = __sdf_match_36;
switch ((__sdf_match_36).sdf_tag) {
case 1: {
    var @__sdf_local_128 = SdfBytes_copy((__sdf_match_36).sdf_success);
    _ = @__sdf_local_128;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_128;
}))();
}
case 2: {
    var @__sdf_local_129 = (__sdf_match_36).sdf_failure;
    _ = @__sdf_local_129;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_129;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_130;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_488 = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_483 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_126;
}))();
    _ = @__sdf_local_483;
    var @__sdf_local_484 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
var __sdf_condition_80 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_479 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_127;
}))();
    _ = @__sdf_local_479;
    var @__sdf_local_480 = ((global::System.Func<int, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 0;
}))());
    _ = @__sdf_local_480;
    _ = default(SdfUnitValue);
    return (@__sdf_local_479 == @__sdf_local_480);
}))();
if (__sdf_condition_80) {
    return new byte[]{};
} else {
    return new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)44);
}))()};
}
}))();
}))();
    _ = @__sdf_local_484;
    var @__sdf_local_485 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_130;
}))();
    _ = @__sdf_local_485;
    var @__sdf_local_486 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)58);
}))()};
    _ = @__sdf_local_486;
    var @__sdf_local_487 = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_481 = ((global::System.Func<byte[][]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@values, (__sdf_copy_0) => {
    return SdfBytes_copy(__sdf_copy_0);
});
}))();
    _ = @__sdf_local_481;
    var @__sdf_local_482 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_127;
}))();
    _ = @__sdf_local_482;
    _ = default(SdfUnitValue);
    return SdfBytes_copy(SdfSeq_read(@__sdf_local_481, @__sdf_local_482));
}))();
    _ = @__sdf_local_487;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_483, @__sdf_local_484, @__sdf_local_485, @__sdf_local_486, @__sdf_local_487};
}))());
    _ = @__sdf_local_488;
    _ = default(SdfUnitValue);
    @__sdf_local_126 = @__sdf_local_488;
    return @__sdf_local_126;
}))();
    @__sdf_local_127 = ((ulong)SdfIntegerOp(@__sdf_local_127, 1UL, '+', ulong.MinValue));
    }
    }
    return ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 1, sdf_success = @__sdf_public_fn_370(((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_489 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_126;
}))();
    _ = @__sdf_local_489;
    var @__sdf_local_490 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)125);
}))()};
    _ = @__sdf_local_490;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_489, @__sdf_local_490};
}))())};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_350(@__sdf_public_type_691 @position) => __SdfFunctionBody___sdf_public_fn_350.@__sdf_public_fn_350(@position);
  private static class __SdfFunctionBody___sdf_public_fn_350 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_350(@__sdf_public_type_691 @position) {
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_491 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "offset";
}))();
    _ = @__sdf_local_491;
    var @__sdf_local_492 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "line";
}))();
    _ = @__sdf_local_492;
    var @__sdf_local_493 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "column";
}))();
    _ = @__sdf_local_493;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_491, @__sdf_local_492, @__sdf_local_493};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_494 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_371((@position).@__sdf_field_717);
}))();
    _ = @__sdf_local_494;
    var @__sdf_local_495 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_371((@position).@__sdf_field_718);
}))();
    _ = @__sdf_local_495;
    var @__sdf_local_496 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_371((@position).@__sdf_field_719);
}))();
    _ = @__sdf_local_496;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_494, @__sdf_local_495, @__sdf_local_496};
}))());
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_351(@__sdf_public_type_693 @range) => __SdfFunctionBody___sdf_public_fn_351.@__sdf_public_fn_351(@range);
  private static class __SdfFunctionBody___sdf_public_fn_351 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_351(@__sdf_public_type_693 @range) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_135 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_350((@range).@__sdf_field_722);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_133 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_133;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_133;
}))();
}
case 2: {
    var @__sdf_local_134 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_134;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_134;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_135;
    var @__sdf_local_138 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_23 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_350((@range).@__sdf_field_723);
}))();
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var @__sdf_local_136 = SdfBytes_copy((__sdf_match_23).sdf_success);
    _ = @__sdf_local_136;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_136;
}))();
}
case 2: {
    var @__sdf_local_137 = (__sdf_match_23).sdf_failure;
    _ = @__sdf_local_137;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_137;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_138;
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_497 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "start";
}))();
    _ = @__sdf_local_497;
    var @__sdf_local_498 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "end";
}))();
    _ = @__sdf_local_498;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_497, @__sdf_local_498};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_499 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_135;
}))();
    _ = @__sdf_local_499;
    var @__sdf_local_500 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_138;
}))();
    _ = @__sdf_local_500;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_499, @__sdf_local_500};
}))());
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_352(@__sdf_public_type_690 @location, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_352.@__sdf_public_fn_352(@location, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_352 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_352(@__sdf_public_type_690 @location, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_143 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<@__sdf_public_type_340, string>>)(() => {
    return @__sdf_public_fn_377(@location, @sources);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_141 = (__sdf_match_2).sdf_success;
    _ = @__sdf_local_141;
    return ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_141;
}))();
}
case 2: {
    var @__sdf_local_142 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_142;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_142;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_143;
    var @__sdf_local_146 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_23 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373(((@__sdf_local_143).@__sdf_field_341).@__sdf_field_712);
}))();
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var @__sdf_local_144 = SdfBytes_copy((__sdf_match_23).sdf_success);
    _ = @__sdf_local_144;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_144;
}))();
}
case 2: {
    var @__sdf_local_145 = (__sdf_match_23).sdf_failure;
    _ = @__sdf_local_145;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_145;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_146;
    var @__sdf_local_150 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_44 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_693>>)(() => {
    var @__sdf_local_502 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    var @__sdf_local_501 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_143;
}))();
    _ = @__sdf_local_501;
    _ = default(SdfUnitValue);
    return (@__sdf_local_501).@__sdf_field_341;
}))();
    _ = @__sdf_local_502;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_502).@__sdf_field_715, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = __sdf_match_44;
switch ((__sdf_match_44).sdf_tag) {
case 1: {
    var @__sdf_local_147 = (__sdf_match_44).sdf_payload;
    _ = @__sdf_local_147;
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_65 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_351(@__sdf_local_147);
}))();
    _ = __sdf_match_65;
switch ((__sdf_match_65).sdf_tag) {
case 1: {
    var @__sdf_local_148 = SdfBytes_copy((__sdf_match_65).sdf_success);
    _ = @__sdf_local_148;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_148;
}))();
}
case 2: {
    var @__sdf_local_149 = (__sdf_match_65).sdf_failure;
    _ = @__sdf_local_149;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_149;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
}
case 0: {
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_347();
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_150;
    var @__sdf_local_157 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_92 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    var @__sdf_local_503 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_143;
}))();
    _ = @__sdf_local_503;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_503).@__sdf_field_342, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = __sdf_match_92;
switch ((__sdf_match_92).sdf_tag) {
case 1: {
    var @__sdf_local_151 = (__sdf_match_92).sdf_payload;
    _ = @__sdf_local_151;
    var @__sdf_local_154 = ((global::System.Func<string>)(() => {
    var __sdf_match_107 = ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    return @__sdf_public_fn_369((@__sdf_local_151).@__sdf_field_716);
}))();
    _ = __sdf_match_107;
switch ((__sdf_match_107).sdf_tag) {
case 1: {
    var @__sdf_local_152 = (__sdf_match_107).sdf_success;
    _ = @__sdf_local_152;
    return ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_152;
}))();
}
case 2: {
    var @__sdf_local_153 = (__sdf_match_107).sdf_failure;
    _ = @__sdf_local_153;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_153;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_154;
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_127 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373(@__sdf_local_154);
}))();
    _ = __sdf_match_127;
switch ((__sdf_match_127).sdf_tag) {
case 1: {
    var @__sdf_local_155 = SdfBytes_copy((__sdf_match_127).sdf_success);
    _ = @__sdf_local_155;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_155;
}))();
}
case 2: {
    var @__sdf_local_156 = (__sdf_match_127).sdf_failure;
    _ = @__sdf_local_156;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_156;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
}
case 0: {
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_347();
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_157;
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_504 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "source";
}))();
    _ = @__sdf_local_504;
    var @__sdf_local_505 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "start";
}))();
    _ = @__sdf_local_505;
    var @__sdf_local_506 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "end";
}))();
    _ = @__sdf_local_506;
    var @__sdf_local_507 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "text";
}))();
    _ = @__sdf_local_507;
    var @__sdf_local_508 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "source_line";
}))();
    _ = @__sdf_local_508;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_504, @__sdf_local_505, @__sdf_local_506, @__sdf_local_507, @__sdf_local_508};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_509 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_146;
}))();
    _ = @__sdf_local_509;
    var @__sdf_local_510 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_371(((@__sdf_local_143).@__sdf_field_341).@__sdf_field_713);
}))();
    _ = @__sdf_local_510;
    var @__sdf_local_511 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_371(((@__sdf_local_143).@__sdf_field_341).@__sdf_field_714);
}))();
    _ = @__sdf_local_511;
    var @__sdf_local_512 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_150;
}))();
    _ = @__sdf_local_512;
    var @__sdf_local_513 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_157;
}))();
    _ = @__sdf_local_513;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_509, @__sdf_local_510, @__sdf_local_511, @__sdf_local_512, @__sdf_local_513};
}))());
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_353(@__sdf_public_type_311 @argument) => __SdfFunctionBody___sdf_public_fn_353.@__sdf_public_fn_353(@argument);
  private static class __SdfFunctionBody___sdf_public_fn_353 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_353(@__sdf_public_type_311 @argument) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_161 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373((@argument).@__sdf_field_312);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_159 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_159;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_159;
}))();
}
case 2: {
    var @__sdf_local_160 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_160;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_160;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_161;
    var @__sdf_local_164 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_23 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373((@argument).@__sdf_field_313);
}))();
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var @__sdf_local_162 = SdfBytes_copy((__sdf_match_23).sdf_success);
    _ = @__sdf_local_162;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_162;
}))();
}
case 2: {
    var @__sdf_local_163 = (__sdf_match_23).sdf_failure;
    _ = @__sdf_local_163;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_163;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_164;
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_514 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "name";
}))();
    _ = @__sdf_local_514;
    var @__sdf_local_515 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "value";
}))();
    _ = @__sdf_local_515;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_514, @__sdf_local_515};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_516 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_161;
}))();
    _ = @__sdf_local_516;
    var @__sdf_local_517 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_164;
}))();
    _ = @__sdf_local_517;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_516, @__sdf_local_517};
}))());
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_354(@__sdf_public_type_314 @message) => __SdfFunctionBody___sdf_public_fn_354.@__sdf_public_fn_354(@message);
  private static class __SdfFunctionBody___sdf_public_fn_354 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_354(@__sdf_public_type_314 @message) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_168 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373((@message).@__sdf_field_315);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_166 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_166;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_166;
}))();
}
case 2: {
    var @__sdf_local_167 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_167;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_167;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_168;
    var @__sdf_local_172 = ((global::System.Func<byte[]>)(() => {
    byte[] @__sdf_local_519 = default!;
    _ = @__sdf_local_519;
    {
    __SdfMaybe<string> @__sdf_scoped_518 = (@message).@__sdf_field_316;
    _ = @__sdf_scoped_518;
    @__sdf_local_519 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_29 = @__sdf_scoped_518;
    _ = __sdf_match_29;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    string @__sdf_scoped_169 = (__sdf_match_29).sdf_payload;
    _ = @__sdf_scoped_169;
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_32 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373(@__sdf_scoped_169);
}))();
    _ = __sdf_match_32;
switch ((__sdf_match_32).sdf_tag) {
case 1: {
    var @__sdf_local_170 = SdfBytes_copy((__sdf_match_32).sdf_success);
    _ = @__sdf_local_170;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_170;
}))();
}
case 2: {
    var @__sdf_local_171 = (__sdf_match_32).sdf_failure;
    _ = @__sdf_local_171;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_171;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
}
case 0: {
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_347();
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    }
    return @__sdf_local_519;
}))();
    _ = @__sdf_local_172;
    var @__sdf_local_176 = ((global::System.Func<byte[][]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_generate(((global::System.Func<ulong>)(() => {
    var @__sdf_local_520 = ((global::System.Func<@__sdf_public_type_311[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@message).@__sdf_field_317, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_520;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_520);
}))(), (@__sdf_local_173) => {
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_79 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_80_0_0 = ((global::System.Func<ulong, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_173;
}))());
    _ = __sdf_arg_80_0_0;
    _ = SdfSeq_read((@message).@__sdf_field_317, __sdf_arg_80_0_0);
    return @__sdf_public_fn_353(SdfSeq_read((@message).@__sdf_field_317, __sdf_arg_80_0_0));
}))();
    _ = __sdf_match_79;
switch ((__sdf_match_79).sdf_tag) {
case 1: {
    var @__sdf_local_174 = SdfBytes_copy((__sdf_match_79).sdf_success);
    _ = @__sdf_local_174;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_174;
}))();
}
case 2: {
    var @__sdf_local_175 = (__sdf_match_79).sdf_failure;
    _ = @__sdf_local_175;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_175;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
});
}))();
    _ = @__sdf_local_176;
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_521 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "fallback";
}))();
    _ = @__sdf_local_521;
    var @__sdf_local_522 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "key";
}))();
    _ = @__sdf_local_522;
    var @__sdf_local_523 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "arguments";
}))();
    _ = @__sdf_local_523;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_521, @__sdf_local_522, @__sdf_local_523};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_524 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_168;
}))();
    _ = @__sdf_local_524;
    var @__sdf_local_525 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_172;
}))();
    _ = @__sdf_local_525;
    var @__sdf_local_526 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_348(@__sdf_local_176);
}))();
    _ = @__sdf_local_526;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_524, @__sdf_local_525, @__sdf_local_526};
}))());
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_355(@__sdf_public_type_318 @label, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_355.@__sdf_public_fn_355(@label, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_355 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_355(@__sdf_public_type_318 @label, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_181 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_352((@label).@__sdf_field_319, @sources);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_179 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_179;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_179;
}))();
}
case 2: {
    var @__sdf_local_180 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_180;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_180;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_181;
    var @__sdf_local_185 = ((global::System.Func<byte[]>)(() => {
    byte[] @__sdf_local_528 = default!;
    _ = @__sdf_local_528;
    {
    __SdfMaybe<@__sdf_public_type_314> @__sdf_scoped_527 = (@label).@__sdf_field_320;
    _ = @__sdf_scoped_527;
    @__sdf_local_528 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_29 = @__sdf_scoped_527;
    _ = __sdf_match_29;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    @__sdf_public_type_314 @__sdf_scoped_182 = (__sdf_match_29).sdf_payload;
    _ = @__sdf_scoped_182;
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_32 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_354(@__sdf_scoped_182);
}))();
    _ = __sdf_match_32;
switch ((__sdf_match_32).sdf_tag) {
case 1: {
    var @__sdf_local_183 = SdfBytes_copy((__sdf_match_32).sdf_success);
    _ = @__sdf_local_183;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_183;
}))();
}
case 2: {
    var @__sdf_local_184 = (__sdf_match_32).sdf_failure;
    _ = @__sdf_local_184;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_184;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
}
case 0: {
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_347();
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    }
    return @__sdf_local_528;
}))();
    _ = @__sdf_local_185;
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_529 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "location";
}))();
    _ = @__sdf_local_529;
    var @__sdf_local_530 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "message";
}))();
    _ = @__sdf_local_530;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_529, @__sdf_local_530};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_531 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_181;
}))();
    _ = @__sdf_local_531;
    var @__sdf_local_532 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_185;
}))();
    _ = @__sdf_local_532;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_531, @__sdf_local_532};
}))());
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_356(@__sdf_public_type_321 @edit, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_356.@__sdf_public_fn_356(@edit, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_356 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_356(@__sdf_public_type_321 @edit, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_190 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_352((@edit).@__sdf_field_322, @sources);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_188 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_188;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_188;
}))();
}
case 2: {
    var @__sdf_local_189 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_189;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_189;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_190;
    var @__sdf_local_193 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_23 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373((@edit).@__sdf_field_323);
}))();
    _ = __sdf_match_23;
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    var @__sdf_local_191 = SdfBytes_copy((__sdf_match_23).sdf_success);
    _ = @__sdf_local_191;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_191;
}))();
}
case 2: {
    var @__sdf_local_192 = (__sdf_match_23).sdf_failure;
    _ = @__sdf_local_192;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_192;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_193;
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_533 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "location";
}))();
    _ = @__sdf_local_533;
    var @__sdf_local_534 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "replacement";
}))();
    _ = @__sdf_local_534;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_533, @__sdf_local_534};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_535 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_190;
}))();
    _ = @__sdf_local_535;
    var @__sdf_local_536 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_193;
}))();
    _ = @__sdf_local_536;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_535, @__sdf_local_536};
}))());
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_357(@__sdf_public_type_324 @fix, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_357.@__sdf_public_fn_357(@fix, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_357 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_357(@__sdf_public_type_324 @fix, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_198 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_354((@fix).@__sdf_field_325);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_196 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_196;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_196;
}))();
}
case 2: {
    var @__sdf_local_197 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_197;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_197;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_198;
    var @__sdf_local_202 = ((global::System.Func<byte[][]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_generate(((global::System.Func<ulong>)(() => {
    var @__sdf_local_537 = ((global::System.Func<@__sdf_public_type_321[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@fix).@__sdf_field_326, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_537;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_537);
}))(), (@__sdf_local_199) => {
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_42 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_43_0_0 = ((global::System.Func<ulong, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_199;
}))());
    _ = __sdf_arg_43_0_0;
    _ = SdfSeq_read((@fix).@__sdf_field_326, __sdf_arg_43_0_0);
    return @__sdf_public_fn_356(SdfSeq_read((@fix).@__sdf_field_326, __sdf_arg_43_0_0), @sources);
}))();
    _ = __sdf_match_42;
switch ((__sdf_match_42).sdf_tag) {
case 1: {
    var @__sdf_local_200 = SdfBytes_copy((__sdf_match_42).sdf_success);
    _ = @__sdf_local_200;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_200;
}))();
}
case 2: {
    var @__sdf_local_201 = (__sdf_match_42).sdf_failure;
    _ = @__sdf_local_201;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_201;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
});
}))();
    _ = @__sdf_local_202;
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_538 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "message";
}))();
    _ = @__sdf_local_538;
    var @__sdf_local_539 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "edits";
}))();
    _ = @__sdf_local_539;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_538, @__sdf_local_539};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_540 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_198;
}))();
    _ = @__sdf_local_540;
    var @__sdf_local_541 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_348(@__sdf_local_202);
}))();
    _ = @__sdf_local_541;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_540, @__sdf_local_541};
}))());
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_358(@__sdf_public_type_327 @diagnostic, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_358.@__sdf_public_fn_358(@diagnostic, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_358 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_358(@__sdf_public_type_327 @diagnostic, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_207 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373((@diagnostic).@__sdf_field_328);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_205 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_205;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_205;
}))();
}
case 2: {
    var @__sdf_local_206 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_206;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_206;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_207;
    var @__sdf_local_211 = ((global::System.Func<byte[]>)(() => {
    byte[] @__sdf_local_543 = default!;
    _ = @__sdf_local_543;
    {
    __SdfMaybe<string> @__sdf_scoped_542 = (@diagnostic).@__sdf_field_329;
    _ = @__sdf_scoped_542;
    @__sdf_local_543 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_29 = @__sdf_scoped_542;
    _ = __sdf_match_29;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    string @__sdf_scoped_208 = (__sdf_match_29).sdf_payload;
    _ = @__sdf_scoped_208;
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_32 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_373(@__sdf_scoped_208);
}))();
    _ = __sdf_match_32;
switch ((__sdf_match_32).sdf_tag) {
case 1: {
    var @__sdf_local_209 = SdfBytes_copy((__sdf_match_32).sdf_success);
    _ = @__sdf_local_209;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_209;
}))();
}
case 2: {
    var @__sdf_local_210 = (__sdf_match_32).sdf_failure;
    _ = @__sdf_local_210;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_210;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
}
case 0: {
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_347();
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    }
    return @__sdf_local_543;
}))();
    _ = @__sdf_local_211;
    var @__sdf_local_214 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_60 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_354((@diagnostic).@__sdf_field_330);
}))();
    _ = __sdf_match_60;
switch ((__sdf_match_60).sdf_tag) {
case 1: {
    var @__sdf_local_212 = SdfBytes_copy((__sdf_match_60).sdf_success);
    _ = @__sdf_local_212;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_212;
}))();
}
case 2: {
    var @__sdf_local_213 = (__sdf_match_60).sdf_failure;
    _ = @__sdf_local_213;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_213;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_214;
    var @__sdf_local_218 = ((global::System.Func<byte[]>)(() => {
    byte[] @__sdf_local_545 = default!;
    _ = @__sdf_local_545;
    {
    __SdfMaybe<@__sdf_public_type_690> @__sdf_scoped_544 = (@diagnostic).@__sdf_field_331;
    _ = @__sdf_scoped_544;
    @__sdf_local_545 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_87 = @__sdf_scoped_544;
    _ = __sdf_match_87;
switch ((__sdf_match_87).sdf_tag) {
case 1: {
    @__sdf_public_type_690 @__sdf_scoped_215 = (__sdf_match_87).sdf_payload;
    _ = @__sdf_scoped_215;
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_90 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_352(@__sdf_scoped_215, @sources);
}))();
    _ = __sdf_match_90;
switch ((__sdf_match_90).sdf_tag) {
case 1: {
    var @__sdf_local_216 = SdfBytes_copy((__sdf_match_90).sdf_success);
    _ = @__sdf_local_216;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_216;
}))();
}
case 2: {
    var @__sdf_local_217 = (__sdf_match_90).sdf_failure;
    _ = @__sdf_local_217;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_217;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
}
case 0: {
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_347();
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    }
    return @__sdf_local_545;
}))();
    _ = @__sdf_local_218;
    var @__sdf_local_222 = ((global::System.Func<byte[][]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_generate(((global::System.Func<ulong>)(() => {
    var @__sdf_local_546 = ((global::System.Func<@__sdf_public_type_318[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@diagnostic).@__sdf_field_332, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_546;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_546);
}))(), (@__sdf_local_219) => {
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_137 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_138_0_0 = ((global::System.Func<ulong, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_219;
}))());
    _ = __sdf_arg_138_0_0;
    _ = SdfSeq_read((@diagnostic).@__sdf_field_332, __sdf_arg_138_0_0);
    return @__sdf_public_fn_355(SdfSeq_read((@diagnostic).@__sdf_field_332, __sdf_arg_138_0_0), @sources);
}))();
    _ = __sdf_match_137;
switch ((__sdf_match_137).sdf_tag) {
case 1: {
    var @__sdf_local_220 = SdfBytes_copy((__sdf_match_137).sdf_success);
    _ = @__sdf_local_220;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_220;
}))();
}
case 2: {
    var @__sdf_local_221 = (__sdf_match_137).sdf_failure;
    _ = @__sdf_local_221;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_221;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
});
}))();
    _ = @__sdf_local_222;
    var @__sdf_local_226 = ((global::System.Func<byte[][]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_generate(((global::System.Func<ulong>)(() => {
    var @__sdf_local_547 = ((global::System.Func<@__sdf_public_type_314[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@diagnostic).@__sdf_field_333, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_547;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_547);
}))(), (@__sdf_local_223) => {
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_183 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_184_0_0 = ((global::System.Func<ulong, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_223;
}))());
    _ = __sdf_arg_184_0_0;
    _ = SdfSeq_read((@diagnostic).@__sdf_field_333, __sdf_arg_184_0_0);
    return @__sdf_public_fn_354(SdfSeq_read((@diagnostic).@__sdf_field_333, __sdf_arg_184_0_0));
}))();
    _ = __sdf_match_183;
switch ((__sdf_match_183).sdf_tag) {
case 1: {
    var @__sdf_local_224 = SdfBytes_copy((__sdf_match_183).sdf_success);
    _ = @__sdf_local_224;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_224;
}))();
}
case 2: {
    var @__sdf_local_225 = (__sdf_match_183).sdf_failure;
    _ = @__sdf_local_225;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_225;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
});
}))();
    _ = @__sdf_local_226;
    var @__sdf_local_230 = ((global::System.Func<byte[][]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_generate(((global::System.Func<ulong>)(() => {
    var @__sdf_local_548 = ((global::System.Func<@__sdf_public_type_324[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@diagnostic).@__sdf_field_334, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_548;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_548);
}))(), (@__sdf_local_227) => {
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_229 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_230_0_0 = ((global::System.Func<ulong, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_227;
}))());
    _ = __sdf_arg_230_0_0;
    _ = SdfSeq_read((@diagnostic).@__sdf_field_334, __sdf_arg_230_0_0);
    return @__sdf_public_fn_357(SdfSeq_read((@diagnostic).@__sdf_field_334, __sdf_arg_230_0_0), @sources);
}))();
    _ = __sdf_match_229;
switch ((__sdf_match_229).sdf_tag) {
case 1: {
    var @__sdf_local_228 = SdfBytes_copy((__sdf_match_229).sdf_success);
    _ = @__sdf_local_228;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_228;
}))();
}
case 2: {
    var @__sdf_local_229 = (__sdf_match_229).sdf_failure;
    _ = @__sdf_local_229;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_229;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
});
}))();
    _ = @__sdf_local_230;
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_549 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "severity";
}))();
    _ = @__sdf_local_549;
    var @__sdf_local_550 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "code";
}))();
    _ = @__sdf_local_550;
    var @__sdf_local_551 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "message";
}))();
    _ = @__sdf_local_551;
    var @__sdf_local_552 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "primary";
}))();
    _ = @__sdf_local_552;
    var @__sdf_local_553 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "labels";
}))();
    _ = @__sdf_local_553;
    var @__sdf_local_554 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "notes";
}))();
    _ = @__sdf_local_554;
    var @__sdf_local_555 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "fixes";
}))();
    _ = @__sdf_local_555;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_549, @__sdf_local_550, @__sdf_local_551, @__sdf_local_552, @__sdf_local_553, @__sdf_local_554, @__sdf_local_555};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_556 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_207;
}))();
    _ = @__sdf_local_556;
    var @__sdf_local_557 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_211;
}))();
    _ = @__sdf_local_557;
    var @__sdf_local_558 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_214;
}))();
    _ = @__sdf_local_558;
    var @__sdf_local_559 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_218;
}))();
    _ = @__sdf_local_559;
    var @__sdf_local_560 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_348(@__sdf_local_222);
}))();
    _ = @__sdf_local_560;
    var @__sdf_local_561 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_348(@__sdf_local_226);
}))();
    _ = @__sdf_local_561;
    var @__sdf_local_562 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_348(@__sdf_local_230);
}))();
    _ = @__sdf_local_562;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_556, @__sdf_local_557, @__sdf_local_558, @__sdf_local_559, @__sdf_local_560, @__sdf_local_561, @__sdf_local_562};
}))());
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_359(@__sdf_public_type_335 @report, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_359.@__sdf_public_fn_359(@report, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_359 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_359(@__sdf_public_type_335 @report, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_236 = ((global::System.Func<byte[][]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_generate(((global::System.Func<ulong>)(() => {
    var @__sdf_local_563 = ((global::System.Func<@__sdf_public_type_327[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@report).@__sdf_field_336, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_563;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_563);
}))(), (@__sdf_local_233) => {
    return ((global::System.Func<byte[]>)(() => {
    var __sdf_match_21 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_arg_22_0_0 = ((global::System.Func<ulong, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_233;
}))());
    _ = __sdf_arg_22_0_0;
    _ = SdfSeq_read((@report).@__sdf_field_336, __sdf_arg_22_0_0);
    return @__sdf_public_fn_358(SdfSeq_read((@report).@__sdf_field_336, __sdf_arg_22_0_0), @sources);
}))();
    _ = __sdf_match_21;
switch ((__sdf_match_21).sdf_tag) {
case 1: {
    var @__sdf_local_234 = SdfBytes_copy((__sdf_match_21).sdf_success);
    _ = @__sdf_local_234;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_234;
}))();
}
case 2: {
    var @__sdf_local_235 = (__sdf_match_21).sdf_failure;
    _ = @__sdf_local_235;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_235;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
});
}))();
    _ = @__sdf_local_236;
    return @__sdf_public_fn_349(((global::System.Func<string[]>)(() => {
    var @__sdf_local_564 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "diagnostics";
}))();
    _ = @__sdf_local_564;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_564};
}))(), ((global::System.Func<byte[][]>)(() => {
    var @__sdf_local_565 = ((global::System.Func<byte[]>)(() => {
    return @__sdf_public_fn_348(@__sdf_local_236);
}))();
    _ = @__sdf_local_565;
    _ = default(SdfUnitValue);
    return new byte[][] {@__sdf_local_565};
}))());
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static @__sdf_public_type_311 @__sdf_public_fn_360(string @name, string @value) => __SdfFunctionBody___sdf_public_fn_360.@__sdf_public_fn_360(@name, @value);
  private static class __SdfFunctionBody___sdf_public_fn_360 {
  public static @__sdf_public_type_311 @__sdf_public_fn_360(string @name, string @value) {
    SdfValidateString(@name);
    SdfValidateString(@value);
    return ((global::System.Func<@__sdf_public_type_311>)(() => {
    var @__sdf_local_566 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @name;
}))();
    _ = @__sdf_local_566;
    var @__sdf_local_567 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @value;
}))();
    _ = @__sdf_local_567;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_311{@__sdf_field_312 = @__sdf_local_566, @__sdf_field_313 = @__sdf_local_567};
}))();
  }
  }
  private static @__sdf_public_type_314 @__sdf_public_fn_361(string @fallback, __SdfMaybe<string> @key, @__sdf_public_type_311[] @arguments) => __SdfFunctionBody___sdf_public_fn_361.@__sdf_public_fn_361(@fallback, @key, @arguments);
  private static class __SdfFunctionBody___sdf_public_fn_361 {
  public static @__sdf_public_type_314 @__sdf_public_fn_361(string @fallback, __SdfMaybe<string> @key, @__sdf_public_type_311[] @arguments) {
    SdfValidateString(@fallback);
    return ((global::System.Func<@__sdf_public_type_314>)(() => {
    var @__sdf_local_568 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @fallback;
}))();
    _ = @__sdf_local_568;
    var @__sdf_local_569 = ((global::System.Func<__SdfMaybe<string>>)(() => {
    _ = default(SdfUnitValue);
    return @key;
}))();
    _ = @__sdf_local_569;
    var @__sdf_local_570 = ((global::System.Func<@__sdf_public_type_311[]>)(() => {
    _ = default(SdfUnitValue);
    return @arguments;
}))();
    _ = @__sdf_local_570;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_314{@__sdf_field_315 = @__sdf_local_568, @__sdf_field_316 = @__sdf_local_569, @__sdf_field_317 = @__sdf_local_570};
}))();
  }
  }
  private static @__sdf_public_type_318 @__sdf_public_fn_362(@__sdf_public_type_690 @location, __SdfMaybe<@__sdf_public_type_314> @message) => __SdfFunctionBody___sdf_public_fn_362.@__sdf_public_fn_362(@location, @message);
  private static class __SdfFunctionBody___sdf_public_fn_362 {
  public static @__sdf_public_type_318 @__sdf_public_fn_362(@__sdf_public_type_690 @location, __SdfMaybe<@__sdf_public_type_314> @message) {
    return ((global::System.Func<@__sdf_public_type_318>)(() => {
    var @__sdf_local_571 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    _ = default(SdfUnitValue);
    return @location;
}))();
    _ = @__sdf_local_571;
    var @__sdf_local_572 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_314>>)(() => {
    _ = default(SdfUnitValue);
    return @message;
}))();
    _ = @__sdf_local_572;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_318{@__sdf_field_319 = @__sdf_local_571, @__sdf_field_320 = @__sdf_local_572};
}))();
  }
  }
  private static @__sdf_public_type_321 @__sdf_public_fn_363(@__sdf_public_type_690 @location, string @replacement) => __SdfFunctionBody___sdf_public_fn_363.@__sdf_public_fn_363(@location, @replacement);
  private static class __SdfFunctionBody___sdf_public_fn_363 {
  public static @__sdf_public_type_321 @__sdf_public_fn_363(@__sdf_public_type_690 @location, string @replacement) {
    SdfValidateString(@replacement);
    return ((global::System.Func<@__sdf_public_type_321>)(() => {
    var @__sdf_local_573 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    _ = default(SdfUnitValue);
    return @location;
}))();
    _ = @__sdf_local_573;
    var @__sdf_local_574 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @replacement;
}))();
    _ = @__sdf_local_574;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_321{@__sdf_field_322 = @__sdf_local_573, @__sdf_field_323 = @__sdf_local_574};
}))();
  }
  }
  private static @__sdf_public_type_324 @__sdf_public_fn_364(@__sdf_public_type_314 @message, @__sdf_public_type_321[] @edits) => __SdfFunctionBody___sdf_public_fn_364.@__sdf_public_fn_364(@message, @edits);
  private static class __SdfFunctionBody___sdf_public_fn_364 {
  public static @__sdf_public_type_324 @__sdf_public_fn_364(@__sdf_public_type_314 @message, @__sdf_public_type_321[] @edits) {
    return ((global::System.Func<@__sdf_public_type_324>)(() => {
    var @__sdf_local_575 = ((global::System.Func<@__sdf_public_type_314>)(() => {
    _ = default(SdfUnitValue);
    return @message;
}))();
    _ = @__sdf_local_575;
    var @__sdf_local_576 = ((global::System.Func<@__sdf_public_type_321[]>)(() => {
    _ = default(SdfUnitValue);
    return @edits;
}))();
    _ = @__sdf_local_576;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_324{@__sdf_field_325 = @__sdf_local_575, @__sdf_field_326 = @__sdf_local_576};
}))();
  }
  }
  private static @__sdf_public_type_327 @__sdf_public_fn_365(string @severity, __SdfMaybe<string> @code, @__sdf_public_type_314 @message, __SdfMaybe<@__sdf_public_type_690> @primary, @__sdf_public_type_318[] @labels, @__sdf_public_type_314[] @notes, @__sdf_public_type_324[] @fixes) => __SdfFunctionBody___sdf_public_fn_365.@__sdf_public_fn_365(@severity, @code, @message, @primary, @labels, @notes, @fixes);
  private static class __SdfFunctionBody___sdf_public_fn_365 {
  public static @__sdf_public_type_327 @__sdf_public_fn_365(string @severity, __SdfMaybe<string> @code, @__sdf_public_type_314 @message, __SdfMaybe<@__sdf_public_type_690> @primary, @__sdf_public_type_318[] @labels, @__sdf_public_type_314[] @notes, @__sdf_public_type_324[] @fixes) {
    SdfValidateString(@severity);
    return ((global::System.Func<@__sdf_public_type_327>)(() => {
    var @__sdf_local_577 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @severity;
}))();
    _ = @__sdf_local_577;
    var @__sdf_local_578 = ((global::System.Func<__SdfMaybe<string>>)(() => {
    _ = default(SdfUnitValue);
    return @code;
}))();
    _ = @__sdf_local_578;
    var @__sdf_local_579 = ((global::System.Func<@__sdf_public_type_314>)(() => {
    _ = default(SdfUnitValue);
    return @message;
}))();
    _ = @__sdf_local_579;
    var @__sdf_local_580 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    _ = default(SdfUnitValue);
    return @primary;
}))();
    _ = @__sdf_local_580;
    var @__sdf_local_581 = ((global::System.Func<@__sdf_public_type_318[]>)(() => {
    _ = default(SdfUnitValue);
    return @labels;
}))();
    _ = @__sdf_local_581;
    var @__sdf_local_582 = ((global::System.Func<@__sdf_public_type_314[]>)(() => {
    _ = default(SdfUnitValue);
    return @notes;
}))();
    _ = @__sdf_local_582;
    var @__sdf_local_583 = ((global::System.Func<@__sdf_public_type_324[]>)(() => {
    _ = default(SdfUnitValue);
    return @fixes;
}))();
    _ = @__sdf_local_583;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_327{@__sdf_field_328 = @__sdf_local_577, @__sdf_field_329 = @__sdf_local_578, @__sdf_field_330 = @__sdf_local_579, @__sdf_field_331 = @__sdf_local_580, @__sdf_field_332 = @__sdf_local_581, @__sdf_field_333 = @__sdf_local_582, @__sdf_field_334 = @__sdf_local_583};
}))();
  }
  }
  private static @__sdf_public_type_335 @__sdf_public_fn_366(@__sdf_public_type_327[] @diagnostics) => __SdfFunctionBody___sdf_public_fn_366.@__sdf_public_fn_366(@diagnostics);
  private static class __SdfFunctionBody___sdf_public_fn_366 {
  public static @__sdf_public_type_335 @__sdf_public_fn_366(@__sdf_public_type_327[] @diagnostics) {
    return ((global::System.Func<@__sdf_public_type_335>)(() => {
    var @__sdf_local_584 = ((global::System.Func<@__sdf_public_type_327[]>)(() => {
    _ = default(SdfUnitValue);
    return @diagnostics;
}))();
    _ = @__sdf_local_584;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_335{@__sdf_field_336 = @__sdf_local_584};
}))();
  }
  }
  private static @__sdf_public_type_337 @__sdf_public_fn_367(string @source, byte[] @input) => __SdfFunctionBody___sdf_public_fn_367.@__sdf_public_fn_367(@source, @input);
  private static class __SdfFunctionBody___sdf_public_fn_367 {
  public static @__sdf_public_type_337 @__sdf_public_fn_367(string @source, byte[] @input) {
    SdfValidateString(@source);
    return ((global::System.Func<@__sdf_public_type_337>)(() => {
    var @__sdf_local_585 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @source;
}))();
    _ = @__sdf_local_585;
    var @__sdf_local_586 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))();
    _ = @__sdf_local_586;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_337{@__sdf_field_338 = @__sdf_local_585, @__sdf_field_339 = @__sdf_local_586};
}))();
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_368(string @text) => __SdfFunctionBody___sdf_public_fn_368.@__sdf_public_fn_368(@text);
  private static class __SdfFunctionBody___sdf_public_fn_368 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_368(string @text) {
    SdfValidateString(@text);
    return ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    var __sdf_match_1 = ((global::System.Func<__SdfOutcome<byte[], @__sdf_public_type_7>>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_685(((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @text;
}))();
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 18446744073709551615UL;
}))());
}))();
    _ = __sdf_match_1;
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    var @__sdf_local_259 = SdfBytes_copy((__sdf_match_1).sdf_success);
    _ = @__sdf_local_259;
    return ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 1, sdf_success = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_259;
}))()};
}))();
}
case 2: {
    return ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-text";
}))()};
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
  }
  }
  private static __SdfOutcome<string, string> @__sdf_public_fn_369(byte[] @input) => __SdfFunctionBody___sdf_public_fn_369.@__sdf_public_fn_369(@input);
  private static class __SdfFunctionBody___sdf_public_fn_369 {
  public static __SdfOutcome<string, string> @__sdf_public_fn_369(byte[] @input) {
    return ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    var __sdf_match_1 = ((global::System.Func<__SdfOutcome<string, @__sdf_public_type_7>>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_686(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfBytes_copy(@input);
}))();
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 18446744073709551615UL;
}))());
}))();
    _ = __sdf_match_1;
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    var @__sdf_local_261 = (__sdf_match_1).sdf_success;
    _ = @__sdf_local_261;
    return ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<string, string>{sdf_tag = 1, sdf_success = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_261;
}))()};
}))();
}
case 2: {
    return ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<string, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-text";
}))()};
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
  }
  }
  private static byte[] @__sdf_public_fn_370(byte[][] @parts) => __SdfFunctionBody___sdf_public_fn_370.@__sdf_public_fn_370(@parts);
  private static class __SdfFunctionBody___sdf_public_fn_370 {
  public static byte[] @__sdf_public_fn_370(byte[][] @parts) {
    var @__sdf_local_263 = new byte[]{};
    _ = @__sdf_local_263;
    foreach (var __sdf_each_264 in ((global::System.Func<byte[][]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@parts, (__sdf_copy_0) => {
    return SdfBytes_copy(__sdf_copy_0);
});
}))()) {
    var @__sdf_local_264 = SdfBytes_copy(__sdf_each_264);
    _ = @__sdf_local_264;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_588 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_687(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_263;
}))(), ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_264;
}))();
}))());
}))();
    _ = @__sdf_local_588;
    _ = default(SdfUnitValue);
    @__sdf_local_263 = @__sdf_local_588;
    return @__sdf_local_263;
}))();
    }
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_263;
}))();
  }
  }
  private static byte[] @__sdf_public_fn_371(ulong @value) => __SdfFunctionBody___sdf_public_fn_371.@__sdf_public_fn_371(@value);
  private static class __SdfFunctionBody___sdf_public_fn_371 {
  public static byte[] @__sdf_public_fn_371(ulong @value) {
    var @__sdf_local_266 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @value;
}))();
}))();
    _ = @__sdf_local_266;
    var @__sdf_local_267 = new byte[]{};
    _ = @__sdf_local_267;
    {
    object __sdf_loop_token_589 = new object();
while (true) {
    try {
    var @__sdf_local_268 = ((global::System.Func<byte>)(() => {
    var @__sdf_local_596 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_594 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 48UL;
}))();
    _ = @__sdf_local_594;
    var @__sdf_local_595 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_592 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_266;
}))();
    _ = @__sdf_local_592;
    var @__sdf_local_593 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 10UL;
}))();
    _ = @__sdf_local_593;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_592, @__sdf_local_593, '%', ulong.MinValue));
}))();
    _ = @__sdf_local_595;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_594, @__sdf_local_595, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_596;
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong, byte>)(__sdf_value => checked((byte)__sdf_value)))(@__sdf_local_596);
}))();
    _ = @__sdf_local_268;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_597 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_687(new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_268;
}))()}, ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_267;
}))());
}))();
    _ = @__sdf_local_597;
    _ = default(SdfUnitValue);
    @__sdf_local_267 = @__sdf_local_597;
    return @__sdf_local_267;
}))();
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_600 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_598 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_266;
}))();
    _ = @__sdf_local_598;
    var @__sdf_local_599 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 10UL;
}))();
    _ = @__sdf_local_599;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_598, @__sdf_local_599, '/', ulong.MinValue));
}))();
    _ = @__sdf_local_600;
    _ = default(SdfUnitValue);
    @__sdf_local_266 = @__sdf_local_600;
    return @__sdf_local_266;
}))();
    } catch (__SdfLoopTransfer transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_loop_token_589)) { if (!transfer.Continuing) break; }
    try {
    if (!SdfLoopCondition(((global::System.Func<bool>)(() => {
    var @__sdf_local_590 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_266;
}))();
    _ = @__sdf_local_590;
    var @__sdf_local_591 = ((global::System.Func<int, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 0;
}))());
    _ = @__sdf_local_591;
    _ = default(SdfUnitValue);
    return (@__sdf_local_590 > @__sdf_local_591);
}))())) {
    break;
    }
    } catch (__SdfLoopTransfer transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_loop_token_589)) { if (!transfer.Continuing) break; }
    }
    }
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_267;
}))();
  }
  }
  private static byte @__sdf_public_fn_372(byte @digit) => __SdfFunctionBody___sdf_public_fn_372.@__sdf_public_fn_372(@digit);
  private static class __SdfFunctionBody___sdf_public_fn_372 {
  public static byte @__sdf_public_fn_372(byte @digit) {
    return ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte>)(() => {
var __sdf_condition_5 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_601 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @digit;
}))());
    _ = @__sdf_local_601;
    var @__sdf_local_602 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 10;
}))();
    _ = @__sdf_local_602;
    _ = default(SdfUnitValue);
    return (@__sdf_local_601 < @__sdf_local_602);
}))();
if (__sdf_condition_5) {
    return ((global::System.Func<byte>)(() => {
    var @__sdf_local_605 = ((global::System.Func<int>)(() => {
    var @__sdf_local_603 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 48;
}))();
    _ = @__sdf_local_603;
    var @__sdf_local_604 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @digit;
}))());
    _ = @__sdf_local_604;
    _ = default(SdfUnitValue);
    return ((int)SdfIntegerOp(@__sdf_local_603, @__sdf_local_604, '+', int.MinValue));
}))();
    _ = @__sdf_local_605;
    _ = default(SdfUnitValue);
    return ((global::System.Func<int, byte>)(__sdf_value => checked((byte)__sdf_value)))(@__sdf_local_605);
}))();
} else {
    return ((global::System.Func<byte>)(() => {
    var @__sdf_local_608 = ((global::System.Func<int>)(() => {
    var @__sdf_local_606 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 87;
}))();
    _ = @__sdf_local_606;
    var @__sdf_local_607 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @digit;
}))());
    _ = @__sdf_local_607;
    _ = default(SdfUnitValue);
    return ((int)SdfIntegerOp(@__sdf_local_606, @__sdf_local_607, '+', int.MinValue));
}))();
    _ = @__sdf_local_608;
    _ = default(SdfUnitValue);
    return ((global::System.Func<int, byte>)(__sdf_value => checked((byte)__sdf_value)))(@__sdf_local_608);
}))();
}
}))();
}))();
  }
  }
  private static __SdfOutcome<byte[], string> @__sdf_public_fn_373(string @text) => __SdfFunctionBody___sdf_public_fn_373.@__sdf_public_fn_373(@text);
  private static class __SdfFunctionBody___sdf_public_fn_373 {
  public static __SdfOutcome<byte[], string> @__sdf_public_fn_373(string @text) {
    SdfValidateString(@text);
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_273 = ((global::System.Func<byte[]>)(() => {
    var __sdf_match_2 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_368(@text);
}))();
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_271 = SdfBytes_copy((__sdf_match_2).sdf_success);
    _ = @__sdf_local_271;
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_271;
}))();
}
case 2: {
    var @__sdf_local_272 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_272;
    throw new __SdfFunctionReturn<__SdfOutcome<byte[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_272;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_273;
    var @__sdf_local_274 = new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)34);
}))()};
    _ = @__sdf_local_274;
    {
    var @__sdf_local_275 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_275;
    while (SdfLoopCondition(((global::System.Func<bool>)(() => {
    var @__sdf_local_610 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_275;
}))();
    _ = @__sdf_local_610;
    var @__sdf_local_611 = SdfBytes_len(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_273;
}))());
    _ = @__sdf_local_611;
    _ = default(SdfUnitValue);
    return (@__sdf_local_610 < @__sdf_local_611);
}))())) {
    var @__sdf_local_276 = SdfBytes_read(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_273;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_275;
}))());
    _ = @__sdf_local_276;
    var @__sdf_local_277 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
var __sdf_condition_73 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_612 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_276;
}))());
    _ = @__sdf_local_612;
    var @__sdf_local_613 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 32;
}))();
    _ = @__sdf_local_613;
    _ = default(SdfUnitValue);
    return (@__sdf_local_612 < @__sdf_local_613);
}))();
if (__sdf_condition_73) {
    return new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)92);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)117);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)48);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)48);
}))(), @__sdf_public_fn_372(((global::System.Func<byte>)(() => {
    var @__sdf_local_616 = ((global::System.Func<int>)(() => {
    var @__sdf_local_614 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_276;
}))());
    _ = @__sdf_local_614;
    var @__sdf_local_615 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 16;
}))();
    _ = @__sdf_local_615;
    _ = default(SdfUnitValue);
    return ((int)SdfIntegerOp(@__sdf_local_614, @__sdf_local_615, '/', int.MinValue));
}))();
    _ = @__sdf_local_616;
    _ = default(SdfUnitValue);
    return ((global::System.Func<int, byte>)(__sdf_value => checked((byte)__sdf_value)))(@__sdf_local_616);
}))()), @__sdf_public_fn_372(((global::System.Func<byte>)(() => {
    var @__sdf_local_619 = ((global::System.Func<int>)(() => {
    var @__sdf_local_617 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_276;
}))());
    _ = @__sdf_local_617;
    var @__sdf_local_618 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 16;
}))();
    _ = @__sdf_local_618;
    _ = default(SdfUnitValue);
    return ((int)SdfIntegerOp(@__sdf_local_617, @__sdf_local_618, '%', int.MinValue));
}))();
    _ = @__sdf_local_619;
    _ = default(SdfUnitValue);
    return ((global::System.Func<int, byte>)(__sdf_value => checked((byte)__sdf_value)))(@__sdf_local_619);
}))())};
} else {
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
var __sdf_condition_177 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_620 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_276;
}))());
    _ = @__sdf_local_620;
    var @__sdf_local_621 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 34;
}))();
    _ = @__sdf_local_621;
    _ = default(SdfUnitValue);
    return (@__sdf_local_620 == @__sdf_local_621);
}))();
if (__sdf_condition_177) {
    return new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)92);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_276;
}))()};
} else {
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
var __sdf_condition_215 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_622 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_276;
}))());
    _ = @__sdf_local_622;
    var @__sdf_local_623 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 92;
}))();
    _ = @__sdf_local_623;
    _ = default(SdfUnitValue);
    return (@__sdf_local_622 == @__sdf_local_623);
}))();
if (__sdf_condition_215) {
    return new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)92);
}))(), ((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_276;
}))()};
} else {
    return new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_276;
}))()};
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
    _ = @__sdf_local_277;
    _ = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_624 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_687(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_274;
}))(), ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_277;
}))());
}))();
    _ = @__sdf_local_624;
    _ = default(SdfUnitValue);
    @__sdf_local_274 = @__sdf_local_624;
    return @__sdf_local_274;
}))();
    @__sdf_local_275 = ((ulong)SdfIntegerOp(@__sdf_local_275, 1UL, '+', ulong.MinValue));
    }
    }
    return ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<byte[], string>{sdf_tag = 1, sdf_success = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_687(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_274;
}))(), new byte[]{((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return ((byte)34);
}))()});
}))()};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<byte[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<string, string> @__sdf_public_fn_374(@__sdf_public_type_335 @diagnostics, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_374.@__sdf_public_fn_374(@diagnostics, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_374 {
  public static __SdfOutcome<string, string> @__sdf_public_fn_374(@__sdf_public_type_335 @diagnostics, @__sdf_public_type_337[] @sources) {
    return ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    var __sdf_match_1 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_346(@diagnostics, @sources);
}))();
    _ = __sdf_match_1;
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    var @__sdf_local_280 = SdfBytes_copy((__sdf_match_1).sdf_success);
    _ = @__sdf_local_280;
    return ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    return @__sdf_public_fn_369(@__sdf_local_280);
}))();
}
case 2: {
    var @__sdf_local_281 = (__sdf_match_1).sdf_failure;
    _ = @__sdf_local_281;
    return ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<string, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_281;
}))()};
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
  }
  }
  private static __SdfOutcome<string, string> @__sdf_public_fn_375(@__sdf_public_type_335 @diagnostics, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_375.@__sdf_public_fn_375(@diagnostics, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_375 {
  public static __SdfOutcome<string, string> @__sdf_public_fn_375(@__sdf_public_type_335 @diagnostics, @__sdf_public_type_337[] @sources) {
    return ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    var __sdf_match_1 = ((global::System.Func<__SdfOutcome<byte[], string>>)(() => {
    return @__sdf_public_fn_359(@diagnostics, @sources);
}))();
    _ = __sdf_match_1;
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    var @__sdf_local_284 = SdfBytes_copy((__sdf_match_1).sdf_success);
    _ = @__sdf_local_284;
    return ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    return @__sdf_public_fn_369(@__sdf_local_284);
}))();
}
case 2: {
    var @__sdf_local_285 = (__sdf_match_1).sdf_failure;
    _ = @__sdf_local_285;
    return ((global::System.Func<__SdfOutcome<string, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<string, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_285;
}))()};
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
  }
  }
  private static SdfUnitValue @__sdf_public_fn_376(string @text) => __SdfFunctionBody___sdf_public_fn_376.@__sdf_public_fn_376(@text);
  private static class __SdfFunctionBody___sdf_public_fn_376 {
  public static SdfUnitValue @__sdf_public_fn_376(string @text) {
    SdfValidateString(@text);
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_678(((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @text;
}))());
}))();
    return default(SdfUnitValue);
  }
  }
  private static __SdfOutcome<@__sdf_public_type_340, string> @__sdf_public_fn_377(@__sdf_public_type_690 @location, @__sdf_public_type_337[] @sources) => __SdfFunctionBody___sdf_public_fn_377.@__sdf_public_fn_377(@location, @sources);
  private static class __SdfFunctionBody___sdf_public_fn_377 {
  public static __SdfOutcome<@__sdf_public_type_340, string> @__sdf_public_fn_377(@__sdf_public_type_690 @location, @__sdf_public_type_337[] @sources) {
    object __sdf_return_token = new object();
    try {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    {
    __SdfMaybe<@__sdf_public_type_693> @__sdf_scoped_672 = (@location).@__sdf_field_715;
    _ = @__sdf_scoped_672;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    var __sdf_match_7 = @__sdf_scoped_672;
    _ = __sdf_match_7;
switch ((__sdf_match_7).sdf_tag) {
case 1: {
    @__sdf_public_type_693 @__sdf_scoped_289 = (__sdf_match_7).sdf_payload;
    _ = @__sdf_scoped_289;
    {
    }
    {
    object __sdf_loop_token_625 = new object();
    foreach (var __sdf_each_290 in ((global::System.Func<@__sdf_public_type_337[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@sources, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_290 = __sdf_each_290;
    _ = @__sdf_local_290;
    try {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_24 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_627 = ((global::System.Func<string>)(() => {
    var @__sdf_local_626 = ((global::System.Func<@__sdf_public_type_337>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_290;
}))();
    _ = @__sdf_local_626;
    _ = default(SdfUnitValue);
    return (@__sdf_local_626).@__sdf_field_338;
}))();
    _ = @__sdf_local_627;
    var @__sdf_local_628 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@location).@__sdf_field_712;
}))();
    _ = @__sdf_local_628;
    _ = default(SdfUnitValue);
    return (@__sdf_local_627 != @__sdf_local_628);
}))();
if (__sdf_condition_24) {
    throw new __SdfLoopTransfer(__sdf_loop_token_625, true);
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    var @__sdf_local_291 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@location).@__sdf_field_712;
}))();
}))();
    _ = @__sdf_local_291;
    var @__sdf_local_292 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_629 = ((global::System.Func<@__sdf_public_type_337>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_290;
}))();
    _ = @__sdf_local_629;
    _ = default(SdfUnitValue);
    return SdfBytes_copy((@__sdf_local_629).@__sdf_field_339);
}))();
}))();
    _ = @__sdf_local_292;
    var @__sdf_local_293 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return (@location).@__sdf_field_713;
}))();
}))();
    _ = @__sdf_local_293;
    var @__sdf_local_294 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return (@location).@__sdf_field_714;
}))();
}))();
    _ = @__sdf_local_294;
    var @__sdf_local_297 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    var __sdf_match_111 = ((global::System.Func<__SdfOutcome<@__sdf_public_type_690, string>>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_699(((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_291;
}))();
}))(), ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_292;
}))();
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_293;
}))();
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_294;
}))());
}))();
    _ = __sdf_match_111;
switch ((__sdf_match_111).sdf_tag) {
case 1: {
    var @__sdf_local_295 = (__sdf_match_111).sdf_success;
    _ = @__sdf_local_295;
    return ((global::System.Func<@__sdf_public_type_690>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_295;
}))();
}
case 2: {
    var @__sdf_local_296 = (__sdf_match_111).sdf_failure;
    _ = @__sdf_local_296;
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_340, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_340, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_340, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_296;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_297;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_172 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_631 = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_630 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_297;
}))();
    _ = @__sdf_local_630;
    _ = default(SdfUnitValue);
    return SdfBytes_copy((@__sdf_local_630).@__sdf_field_716);
}))();
    _ = @__sdf_local_631;
    var @__sdf_local_632 = ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfBytes_copy((@location).@__sdf_field_716);
}))();
    _ = @__sdf_local_632;
    _ = default(SdfUnitValue);
    return (!SdfBytes_equal(@__sdf_local_631, @__sdf_local_632));
}))();
if (__sdf_condition_172) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_340, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_340, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_340, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "source-snapshot-mismatch";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    var @__sdf_local_298 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_298;
    {
    var @__sdf_local_299 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_299;
    while (SdfLoopCondition(((global::System.Func<bool>)(() => {
    var @__sdf_local_634 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_299;
}))();
    _ = @__sdf_local_634;
    var @__sdf_local_635 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_293;
}))();
    _ = @__sdf_local_635;
    _ = default(SdfUnitValue);
    return (@__sdf_local_634 < @__sdf_local_635);
}))())) {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_255 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_636 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(SdfBytes_read(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_292;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_299;
}))()));
    _ = @__sdf_local_636;
    var @__sdf_local_637 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 10;
}))();
    _ = @__sdf_local_637;
    _ = default(SdfUnitValue);
    return (@__sdf_local_636 == @__sdf_local_637);
}))();
if (__sdf_condition_255) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_640 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_638 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_299;
}))();
    _ = @__sdf_local_638;
    var @__sdf_local_639 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_639;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_638, @__sdf_local_639, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_640;
    _ = default(SdfUnitValue);
    @__sdf_local_298 = @__sdf_local_640;
    return @__sdf_local_298;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    @__sdf_local_299 = ((ulong)SdfIntegerOp(@__sdf_local_299, 1UL, '+', ulong.MinValue));
    }
    }
    var @__sdf_local_300 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_293;
}))();
    _ = @__sdf_local_300;
    while (SdfLoopCondition(((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_333 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_642 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_300;
}))();
    _ = @__sdf_local_642;
    var @__sdf_local_643 = SdfBytes_len(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_292;
}))());
    _ = @__sdf_local_643;
    _ = default(SdfUnitValue);
    return (@__sdf_local_642 < @__sdf_local_643);
}))();
if (__sdf_condition_333) {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_359 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_644 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(SdfBytes_read(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_292;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_300;
}))()));
    _ = @__sdf_local_644;
    var @__sdf_local_645 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 10;
}))();
    _ = @__sdf_local_645;
    _ = default(SdfUnitValue);
    return (@__sdf_local_644 != @__sdf_local_645);
}))();
if (__sdf_condition_359) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_648 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_646 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_300;
}))();
    _ = @__sdf_local_646;
    var @__sdf_local_647 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_647;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_646, @__sdf_local_647, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_648;
    _ = default(SdfUnitValue);
    @__sdf_local_300 = @__sdf_local_648;
    return @__sdf_local_300;
}))();
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
}
}))();
}))())) {
    }
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_438 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_649 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_300;
}))();
    _ = @__sdf_local_649;
    var @__sdf_local_650 = SdfBytes_len(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_292;
}))());
    _ = @__sdf_local_650;
    _ = default(SdfUnitValue);
    return (@__sdf_local_649 < @__sdf_local_650);
}))();
if (__sdf_condition_438) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_464 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_651 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_300;
}))();
    _ = @__sdf_local_651;
    var @__sdf_local_652 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_298;
}))();
    _ = @__sdf_local_652;
    _ = default(SdfUnitValue);
    return (@__sdf_local_651 > @__sdf_local_652);
}))();
if (__sdf_condition_464) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_489 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_655 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(SdfBytes_read(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_292;
}))(), ((global::System.Func<ulong>)(() => {
    var @__sdf_local_653 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_300;
}))();
    _ = @__sdf_local_653;
    var @__sdf_local_654 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_654;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_653, @__sdf_local_654, '-', ulong.MinValue));
}))()));
    _ = @__sdf_local_655;
    var @__sdf_local_656 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 13;
}))();
    _ = @__sdf_local_656;
    _ = default(SdfUnitValue);
    return (@__sdf_local_655 == @__sdf_local_656);
}))();
if (__sdf_condition_489) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_659 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_657 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_300;
}))();
    _ = @__sdf_local_657;
    var @__sdf_local_658 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_658;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_657, @__sdf_local_658, '-', ulong.MinValue));
}))();
    _ = @__sdf_local_659;
    _ = default(SdfUnitValue);
    @__sdf_local_300 = @__sdf_local_659;
    return @__sdf_local_300;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    var @__sdf_local_303 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    var __sdf_match_583 = ((global::System.Func<__SdfOutcome<@__sdf_public_type_690, string>>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_public_fn_699(((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_291;
}))(), ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_292;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_298;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_300;
}))());
}))();
    _ = __sdf_match_583;
switch ((__sdf_match_583).sdf_tag) {
case 1: {
    var @__sdf_local_301 = (__sdf_match_583).sdf_success;
    _ = @__sdf_local_301;
    return ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfMaybe<@__sdf_public_type_690>{sdf_tag = 1, sdf_payload = ((global::System.Func<@__sdf_public_type_690>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_301;
}))()};
}))();
}
case 2: {
    var @__sdf_local_302 = (__sdf_match_583).sdf_failure;
    _ = @__sdf_local_302;
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_340, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_340, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_340, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_302;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_303;
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_340, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_340, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_340, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_340>)(() => {
    var @__sdf_local_304 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    return @__sdf_public_fn_378(@__sdf_local_297, @__sdf_local_303);
}))();
    _ = @__sdf_local_304;
    return ((global::System.Func<@__sdf_public_type_340>)(() => {
    var @__sdf_local_662 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    var @__sdf_local_660 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_304;
}))();
    _ = @__sdf_local_660;
    _ = default(SdfUnitValue);
    return (@__sdf_local_660).@__sdf_field_341;
}))();
    _ = @__sdf_local_662;
    var @__sdf_local_663 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    var @__sdf_local_661 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_304;
}))();
    _ = @__sdf_local_661;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_661).@__sdf_field_342, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_663;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_340{@__sdf_field_341 = @__sdf_local_662, @__sdf_field_342 = @__sdf_local_663};
}))();
}))();
}))()};
}))());
    } catch (__SdfLoopTransfer transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_loop_token_625)) { if (!transfer.Continuing) break; }
    }
    }
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_340, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_340, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_340, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_340>)(() => {
    var @__sdf_local_305 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    var __sdf_arg_692_1 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    _ = default(SdfUnitValue);
    return default(__SdfMaybe<@__sdf_public_type_690>);
}))();
    _ = __sdf_arg_692_1;
    return @__sdf_public_fn_378(@location, __sdf_arg_692_1);
}))();
    _ = @__sdf_local_305;
    return ((global::System.Func<@__sdf_public_type_340>)(() => {
    var @__sdf_local_666 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    var @__sdf_local_664 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_305;
}))();
    _ = @__sdf_local_664;
    _ = default(SdfUnitValue);
    return (@__sdf_local_664).@__sdf_field_341;
}))();
    _ = @__sdf_local_666;
    var @__sdf_local_667 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    var @__sdf_local_665 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_305;
}))();
    _ = @__sdf_local_665;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_665).@__sdf_field_342, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_667;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_340{@__sdf_field_341 = @__sdf_local_666, @__sdf_field_342 = @__sdf_local_667};
}))();
}))();
}))()};
}))());
}
case 0: {
    {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_340, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_340, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_340, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_340>)(() => {
    var @__sdf_local_306 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    var __sdf_arg_747_1 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    _ = default(SdfUnitValue);
    return default(__SdfMaybe<@__sdf_public_type_690>);
}))();
    _ = __sdf_arg_747_1;
    return @__sdf_public_fn_378(@location, __sdf_arg_747_1);
}))();
    _ = @__sdf_local_306;
    return ((global::System.Func<@__sdf_public_type_340>)(() => {
    var @__sdf_local_670 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    var @__sdf_local_668 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_306;
}))();
    _ = @__sdf_local_668;
    _ = default(SdfUnitValue);
    return (@__sdf_local_668).@__sdf_field_341;
}))();
    _ = @__sdf_local_670;
    var @__sdf_local_671 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    var @__sdf_local_669 = ((global::System.Func<@__sdf_public_type_340>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_306;
}))();
    _ = @__sdf_local_669;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_669).@__sdf_field_342, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_671;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_340{@__sdf_field_341 = @__sdf_local_670, @__sdf_field_342 = @__sdf_local_671};
}))();
}))();
}))()};
}))());
    }
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    throw new global::System.InvalidOperationException("unreachable transfer");
    }
}))();
    throw new global::System.InvalidOperationException("unreachable transfer");
    } catch (__SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_340, string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static @__sdf_public_type_340 @__sdf_public_fn_378(@__sdf_public_type_690 @location, __SdfMaybe<@__sdf_public_type_690> @excerpt) => __SdfFunctionBody___sdf_public_fn_378.@__sdf_public_fn_378(@location, @excerpt);
  private static class __SdfFunctionBody___sdf_public_fn_378 {
  public static @__sdf_public_type_340 @__sdf_public_fn_378(@__sdf_public_type_690 @location, __SdfMaybe<@__sdf_public_type_690> @excerpt) {
    @__sdf_public_type_690 @__sdf_local_309 = default!;
    _ = @__sdf_local_309;
    var @__sdf_local_310 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    _ = default(SdfUnitValue);
    return default(__SdfMaybe<@__sdf_public_type_690>);
}))();
    _ = @__sdf_local_310;
    _ = ((global::System.Func<@__sdf_public_type_690>)(() => {
    var @__sdf_local_673 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_690>)(() => {
    _ = default(SdfUnitValue);
    return @location;
}))();
}))();
    _ = @__sdf_local_673;
    _ = default(SdfUnitValue);
    @__sdf_local_309 = @__sdf_local_673;
    return @__sdf_local_309;
}))();
    _ = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    var @__sdf_local_674 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    _ = default(SdfUnitValue);
    return SdfMaybe_copy(@excerpt, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
}))();
    _ = @__sdf_local_674;
    _ = default(SdfUnitValue);
    @__sdf_local_310 = @__sdf_local_674;
    return @__sdf_local_310;
}))();
    return ((global::System.Func<@__sdf_public_type_340>)(() => {
    var @__sdf_local_675 = ((global::System.Func<@__sdf_public_type_690>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_309;
}))();
    _ = @__sdf_local_675;
    var @__sdf_local_676 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_690>>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_310;
}))();
    _ = @__sdf_local_676;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_340{@__sdf_field_341 = @__sdf_local_675, @__sdf_field_342 = @__sdf_local_676};
}))();
  }
  }
  private static SdfUnitValue @__sdf_public_fn_678(string @argument0) => __SdfFunctionBody___sdf_public_fn_678.@__sdf_public_fn_678(@argument0);
  private static class __SdfFunctionBody___sdf_public_fn_678 {
  public static SdfUnitValue @__sdf_public_fn_678(string @argument0) {
    SdfValidateString(@argument0);
    global::System.Console.WriteLine(@argument0);
    return default(SdfUnitValue);
  }
  }
  private static __SdfOutcome<byte[], @__sdf_public_type_7> @__sdf_public_fn_685(string @argument0, ulong @argument1) => __SdfFunctionBody___sdf_public_fn_685.@__sdf_public_fn_685(@argument0, @argument1);
  private static class __SdfFunctionBody___sdf_public_fn_685 {
  public static __SdfOutcome<byte[], @__sdf_public_type_7> @__sdf_public_fn_685(string @argument0, ulong @argument1) {
    SdfValidateString(@argument0);
    return @__sdf_public_fn_16(@argument0, @argument1);
  }
  }
  private static __SdfOutcome<string, @__sdf_public_type_7> @__sdf_public_fn_686(byte[] @argument0, ulong @argument1) => __SdfFunctionBody___sdf_public_fn_686.@__sdf_public_fn_686(@argument0, @argument1);
  private static class __SdfFunctionBody___sdf_public_fn_686 {
  public static __SdfOutcome<string, @__sdf_public_type_7> @__sdf_public_fn_686(byte[] @argument0, ulong @argument1) {
    return @__sdf_public_fn_13(@argument0, @argument1);
  }
  }
  private static byte[] @__sdf_public_fn_687(byte[] @argument0, byte[] @argument1) => __SdfFunctionBody___sdf_public_fn_687.@__sdf_public_fn_687(@argument0, @argument1);
  private static class __SdfFunctionBody___sdf_public_fn_687 {
  public static byte[] @__sdf_public_fn_687(byte[] @argument0, byte[] @argument1) {
    return SdfBytes_concat(@argument0, @argument1);
  }
  }
  private static __SdfOutcome<@__sdf_public_type_690, string> @__sdf_public_fn_699(string @arg0, byte[] @arg1, ulong @arg2, ulong @arg3) => __SdfFunctionBody___sdf_public_fn_699.@__sdf_public_fn_699(@arg0, @arg1, @arg2, @arg3);
  private static class __SdfFunctionBody___sdf_public_fn_699 {
  public static __SdfOutcome<@__sdf_public_type_690, string> @__sdf_public_fn_699(string @arg0, byte[] @arg1, ulong @arg2, ulong @arg3) {
    SdfValidateString(@arg0);
    return __sdf_public_in_result(global::@provenance.Api.@TextLocation(@arg0, __sdf_public_bytes(@arg1), @arg2, @arg3), __sdf_item_0 => __sdf_public_in_690(__sdf_item_0), __sdf_item_0 => __sdf_public_string(__sdf_item_0));
  }
  }
}

#nullable enable
public sealed record @MessageArg {
public required string @Name {get; init;}
public required string @ValueValue {get; init;}
}
public static partial class Api {
private static __sdf_public_type_311 __sdf_public_in_311(@MessageArg value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_311 {
@__sdf_field_312 = __sdf_public_string(value.@Name),
@__sdf_field_313 = __sdf_public_string(value.@ValueValue),
};
}
private static @MessageArg __sdf_public_out_311(__sdf_public_type_311 value) {
return new @MessageArg {
@Name = value.@__sdf_field_312,
@ValueValue = value.@__sdf_field_313,
};
}
}
public sealed record @Message {
public required string @Fallback {get; init;}
public required __SdfPublicRuntime.SdfPresence<string> @Key {get; init;}
public required global::@core_diag.@MessageArg[] @Arguments {get; init;}
}
public static partial class Api {
private static __sdf_public_type_314 __sdf_public_in_314(@Message value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_314 {
@__sdf_field_315 = __sdf_public_string(value.@Fallback),
@__sdf_field_316 = __sdf_public_in_maybe(value.@Key, __sdf_item_0 => __sdf_public_string(__sdf_item_0)),
@__sdf_field_317 = __sdf_public_sequence(value.@Arguments, __sdf_item_0 => __sdf_public_in_311(__sdf_item_0)),
};
}
private static @Message __sdf_public_out_314(__sdf_public_type_314 value) {
return new @Message {
@Fallback = value.@__sdf_field_315,
@Key = __sdf_public_out_maybe(value.@__sdf_field_316, __sdf_item_0 => __sdf_item_0),
@Arguments = __sdf_public_sequence(value.@__sdf_field_317, __sdf_item_0 => __sdf_public_out_311(__sdf_item_0)),
};
}
}
public sealed record @Label {
public required @__sdf_public_native_type_690 @Location {get; init;}
public required __SdfPublicRuntime.SdfPresence<global::@core_diag.@Message> @Message {get; init;}
}
public static partial class Api {
private static __sdf_public_type_318 __sdf_public_in_318(@Label value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_318 {
@__sdf_field_319 = __sdf_public_in_690(value.@Location),
@__sdf_field_320 = __sdf_public_in_maybe(value.@Message, __sdf_item_0 => __sdf_public_in_314(__sdf_item_0)),
};
}
private static @Label __sdf_public_out_318(__sdf_public_type_318 value) {
return new @Label {
@Location = __sdf_public_out_690(value.@__sdf_field_319),
@Message = __sdf_public_out_maybe(value.@__sdf_field_320, __sdf_item_0 => __sdf_public_out_314(__sdf_item_0)),
};
}
}
public sealed record @TextEdit {
public required @__sdf_public_native_type_690 @Location {get; init;}
public required string @Replacement {get; init;}
}
public static partial class Api {
private static __sdf_public_type_321 __sdf_public_in_321(@TextEdit value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_321 {
@__sdf_field_322 = __sdf_public_in_690(value.@Location),
@__sdf_field_323 = __sdf_public_string(value.@Replacement),
};
}
private static @TextEdit __sdf_public_out_321(__sdf_public_type_321 value) {
return new @TextEdit {
@Location = __sdf_public_out_690(value.@__sdf_field_322),
@Replacement = value.@__sdf_field_323,
};
}
}
public sealed record @SuggestedFix {
public required global::@core_diag.@Message @Message {get; init;}
public required global::@core_diag.@TextEdit[] @Edits {get; init;}
}
public static partial class Api {
private static __sdf_public_type_324 __sdf_public_in_324(@SuggestedFix value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_324 {
@__sdf_field_325 = __sdf_public_in_314(value.@Message),
@__sdf_field_326 = __sdf_public_sequence(value.@Edits, __sdf_item_0 => __sdf_public_in_321(__sdf_item_0)),
};
}
private static @SuggestedFix __sdf_public_out_324(__sdf_public_type_324 value) {
return new @SuggestedFix {
@Message = __sdf_public_out_314(value.@__sdf_field_325),
@Edits = __sdf_public_sequence(value.@__sdf_field_326, __sdf_item_0 => __sdf_public_out_321(__sdf_item_0)),
};
}
}
public sealed record @Diagnostic {
public required string @Severity {get; init;}
public required __SdfPublicRuntime.SdfPresence<string> @Code {get; init;}
public required global::@core_diag.@Message @Message {get; init;}
public required __SdfPublicRuntime.SdfPresence<@__sdf_public_native_type_690> @Primary {get; init;}
public required global::@core_diag.@Label[] @Labels {get; init;}
public required global::@core_diag.@Message[] @Notes {get; init;}
public required global::@core_diag.@SuggestedFix[] @Fixes {get; init;}
}
public static partial class Api {
private static __sdf_public_type_327 __sdf_public_in_327(@Diagnostic value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_327 {
@__sdf_field_328 = __sdf_public_string(value.@Severity),
@__sdf_field_329 = __sdf_public_in_maybe(value.@Code, __sdf_item_0 => __sdf_public_string(__sdf_item_0)),
@__sdf_field_330 = __sdf_public_in_314(value.@Message),
@__sdf_field_331 = __sdf_public_in_maybe(value.@Primary, __sdf_item_0 => __sdf_public_in_690(__sdf_item_0)),
@__sdf_field_332 = __sdf_public_sequence(value.@Labels, __sdf_item_0 => __sdf_public_in_318(__sdf_item_0)),
@__sdf_field_333 = __sdf_public_sequence(value.@Notes, __sdf_item_0 => __sdf_public_in_314(__sdf_item_0)),
@__sdf_field_334 = __sdf_public_sequence(value.@Fixes, __sdf_item_0 => __sdf_public_in_324(__sdf_item_0)),
};
}
private static @Diagnostic __sdf_public_out_327(__sdf_public_type_327 value) {
return new @Diagnostic {
@Severity = value.@__sdf_field_328,
@Code = __sdf_public_out_maybe(value.@__sdf_field_329, __sdf_item_0 => __sdf_item_0),
@Message = __sdf_public_out_314(value.@__sdf_field_330),
@Primary = __sdf_public_out_maybe(value.@__sdf_field_331, __sdf_item_0 => __sdf_public_out_690(__sdf_item_0)),
@Labels = __sdf_public_sequence(value.@__sdf_field_332, __sdf_item_0 => __sdf_public_out_318(__sdf_item_0)),
@Notes = __sdf_public_sequence(value.@__sdf_field_333, __sdf_item_0 => __sdf_public_out_314(__sdf_item_0)),
@Fixes = __sdf_public_sequence(value.@__sdf_field_334, __sdf_item_0 => __sdf_public_out_324(__sdf_item_0)),
};
}
}
public sealed record @DiagnosticSet {
public required global::@core_diag.@Diagnostic[] @Diagnostics {get; init;}
}
public static partial class Api {
private static __sdf_public_type_335 __sdf_public_in_335(@DiagnosticSet value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_335 {
@__sdf_field_336 = __sdf_public_sequence(value.@Diagnostics, __sdf_item_0 => __sdf_public_in_327(__sdf_item_0)),
};
}
private static @DiagnosticSet __sdf_public_out_335(__sdf_public_type_335 value) {
return new @DiagnosticSet {
@Diagnostics = __sdf_public_sequence(value.@__sdf_field_336, __sdf_item_0 => __sdf_public_out_327(__sdf_item_0)),
};
}
}
public sealed record @SourceSnapshot {
public required string @Source {get; init;}
public required byte[] @Input {get; init;}
}
public static partial class Api {
private static __sdf_public_type_337 __sdf_public_in_337(@SourceSnapshot value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_337 {
@__sdf_field_338 = __sdf_public_string(value.@Source),
@__sdf_field_339 = __sdf_public_bytes(value.@Input),
};
}
private static @SourceSnapshot __sdf_public_out_337(__sdf_public_type_337 value) {
return new @SourceSnapshot {
@Source = value.@__sdf_field_338,
@Input = __sdf_public_bytes(value.@__sdf_field_339),
};
}
}
public static partial class Api {
private static __SdfValueSlot<T> __sdf_public_output<T>(object slot, global::System.Func<T> read, global::System.Action<T> write) =>
    slot is null ? throw new __SdfPublicRuntime.SdfTrap() : new(read, write);
private static SdfUnitValue __sdf_public_in_unit(__SdfPublicRuntime.SdfUnitValue value) => new();
private static __SdfPublicRuntime.SdfUnitValue __sdf_public_out_unit(SdfUnitValue value) => new();
private static string __sdf_public_string(string value) {
    try { SdfValidateString(value); } catch (global::System.ArgumentException) { throw new __SdfPublicRuntime.SdfTrap(); }
    return value;
}
private static byte[] __sdf_public_bytes(byte[] value) =>
    value is null ? throw new __SdfPublicRuntime.SdfTrap() : (byte[])value.Clone();
private static B[] __sdf_public_sequence<A,B>(A[] value, global::System.Converter<A,B> convert) =>
    value is null ? throw new __SdfPublicRuntime.SdfTrap() : global::System.Array.ConvertAll(value, convert);
private static __SdfMaybe<T> __sdf_public_in_nullable<T>(T? value) where T : struct =>
    value.HasValue ? new() { sdf_tag = 1, sdf_payload = value.Value } : default;
private static T? __sdf_public_out_nullable<T>(__SdfMaybe<T> value) where T : struct =>
    value.sdf_tag == 1 ? value.sdf_payload : null;
private static __SdfMaybe<B> __sdf_public_in_maybe<A,B>(__SdfPublicRuntime.SdfPresence<A> value, global::System.Func<A,B> convert) =>
    value.HasValue ? new() { sdf_tag = 1, sdf_payload = convert(value.Value!) } : default;
private static __SdfPublicRuntime.SdfPresence<B> __sdf_public_out_maybe<A,B>(__SdfMaybe<A> value, global::System.Func<A,B> convert) =>
    value.sdf_tag == 1 ? new(true, convert(value.sdf_payload)) : new(false, default);
private static __SdfOutcome<B,F> __sdf_public_in_result<A,E,B,F>(__SdfPublicRuntime.SdfResult<A,E> value,
    global::System.Func<A,B> success, global::System.Func<E,F> failure) =>
    value.IsOk ? new() { sdf_tag = 1, sdf_success = success(value.Value!) } : new() { sdf_tag = 2, sdf_failure = failure(value.Error!) };
private static __SdfPublicRuntime.SdfResult<B,F> __sdf_public_out_result<A,E,B,F>(__SdfOutcome<A,E> value,
    global::System.Func<A,B> success, global::System.Func<E,F> failure) => value.sdf_tag switch {
        1 => new(true, success(value.sdf_success), default),
        2 => new(false, default, failure(value.sdf_failure)),
        _ => throw new __SdfPublicRuntime.SdfTrap(),
    };

public static global::@core_diag.@MessageArg @MakeMessageArg(string @name, string @value) => __sdf_public_out_311(__sdf_public_fn_360(__sdf_public_string(@name), __sdf_public_string(@value)));
public static global::@core_diag.@Message @MakeMessage(string @fallback, __SdfPublicRuntime.SdfPresence<string> @key, global::@core_diag.@MessageArg[] @arguments) => __sdf_public_out_314(__sdf_public_fn_361(__sdf_public_string(@fallback), __sdf_public_in_maybe(@key, __sdf_item_0 => __sdf_public_string(__sdf_item_0)), __sdf_public_sequence(@arguments, __sdf_item_0 => __sdf_public_in_311(__sdf_item_0))));
public static global::@core_diag.@Label @MakeLabel(@__sdf_public_native_type_690 @location, __SdfPublicRuntime.SdfPresence<global::@core_diag.@Message> @message) => __sdf_public_out_318(__sdf_public_fn_362(__sdf_public_in_690(@location), __sdf_public_in_maybe(@message, __sdf_item_0 => __sdf_public_in_314(__sdf_item_0))));
public static global::@core_diag.@TextEdit @MakeTextEdit(@__sdf_public_native_type_690 @location, string @replacement) => __sdf_public_out_321(__sdf_public_fn_363(__sdf_public_in_690(@location), __sdf_public_string(@replacement)));
public static global::@core_diag.@SuggestedFix @MakeSuggestedFix(global::@core_diag.@Message @message, global::@core_diag.@TextEdit[] @edits) => __sdf_public_out_324(__sdf_public_fn_364(__sdf_public_in_314(@message), __sdf_public_sequence(@edits, __sdf_item_0 => __sdf_public_in_321(__sdf_item_0))));
public static global::@core_diag.@Diagnostic @MakeDiagnostic(string @severity, __SdfPublicRuntime.SdfPresence<string> @code, global::@core_diag.@Message @message, __SdfPublicRuntime.SdfPresence<@__sdf_public_native_type_690> @primary, global::@core_diag.@Label[] @labels, global::@core_diag.@Message[] @notes, global::@core_diag.@SuggestedFix[] @fixes) => __sdf_public_out_327(__sdf_public_fn_365(__sdf_public_string(@severity), __sdf_public_in_maybe(@code, __sdf_item_0 => __sdf_public_string(__sdf_item_0)), __sdf_public_in_314(@message), __sdf_public_in_maybe(@primary, __sdf_item_0 => __sdf_public_in_690(__sdf_item_0)), __sdf_public_sequence(@labels, __sdf_item_0 => __sdf_public_in_318(__sdf_item_0)), __sdf_public_sequence(@notes, __sdf_item_0 => __sdf_public_in_314(__sdf_item_0)), __sdf_public_sequence(@fixes, __sdf_item_0 => __sdf_public_in_324(__sdf_item_0))));
public static global::@core_diag.@DiagnosticSet @MakeDiagnosticSet(global::@core_diag.@Diagnostic[] @diagnostics) => __sdf_public_out_335(__sdf_public_fn_366(__sdf_public_sequence(@diagnostics, __sdf_item_0 => __sdf_public_in_327(__sdf_item_0))));
public static global::@core_diag.@SourceSnapshot @MakeSourceSnapshot(string @source, byte[] @input) => __sdf_public_out_337(__sdf_public_fn_367(__sdf_public_string(@source), __sdf_public_bytes(@input)));
public static __SdfPublicRuntime.SdfResult<string, string> @RenderHuman(global::@core_diag.@DiagnosticSet @diagnostics, global::@core_diag.@SourceSnapshot[] @sources) => __sdf_public_out_result(__sdf_public_fn_374(__sdf_public_in_335(@diagnostics), __sdf_public_sequence(@sources, __sdf_item_0 => __sdf_public_in_337(__sdf_item_0))), __sdf_item_0 => __sdf_item_0, __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfResult<string, string> @RenderJson(global::@core_diag.@DiagnosticSet @diagnostics, global::@core_diag.@SourceSnapshot[] @sources) => __sdf_public_out_result(__sdf_public_fn_375(__sdf_public_in_335(@diagnostics), __sdf_public_sequence(@sources, __sdf_item_0 => __sdf_public_in_337(__sdf_item_0))), __sdf_item_0 => __sdf_item_0, __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfUnitValue @WriteConsole(string @text) => __sdf_public_out_unit(__sdf_public_fn_376(__sdf_public_string(@text)));
}
