package core_diag
import("fmt";"math/big";. "github.com/system-design-foundry/provenance/dist/go/builder-runtime")
func SdfBtSnapshot(source,maximum *SdfValue)*SdfValue {
    n:=SdfByteLength(source)
    if new(big.Int).SetUint64(n).Cmp(new(big.Int).SetUint64(SdfU64(maximum)))>0{return SdfPack("err",[]*SdfValue{SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(SdfN(fmt.Sprint(n),64,false),maximum)})}
    return SdfPack("ok",[]*SdfValue{SdfDetach(source)})
}
func SdfBtDecode(source,maximum *SdfValue)*SdfValue {
    n:=SdfByteLength(source)
    if new(big.Int).SetUint64(n).Cmp(new(big.Int).SetUint64(SdfU64(maximum)))>0{return SdfPack("err",[]*SdfValue{SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(SdfN(fmt.Sprint(n),64,false),maximum)})}
    chars:=make([]rune,0)
    for i:=uint64(0);i<n; {
        start:=i;a:=int(SdfReadByte(source,i));i++
        width,scalar,low,high:=0,a,0x80,0xbf
        if a<0x80 {} else if a>=0xc2&&a<=0xdf {width=1;scalar=a&31} else if a>=0xe0&&a<=0xef {width=2;scalar=a&15;if a==0xe0 {low=0xa0};if a==0xed {high=0x9f}} else if a>=0xf0&&a<=0xf4 {width=3;scalar=a&7;if a==0xf0 {low=0x90};if a==0xf4 {high=0x8f}} else {return SdfPack("err",[]*SdfValue{SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfN(fmt.Sprint(start),64,false))})}
        if uint64(width)>n-i {return SdfPack("err",[]*SdfValue{SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfN(fmt.Sprint(start),64,false))})}
        for j:=0;j<width;j++ {next:=int(SdfReadByte(source,i));i++;lo,hi:=0x80,0xbf;if j==0 {lo=low;hi=high};if next<lo||next>hi {return SdfPack("err",[]*SdfValue{SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfN(fmt.Sprint(start),64,false))})};scalar=(scalar<<6)|(next&63)}
        chars=append(chars,rune(scalar))
    }
    return SdfPack("ok",[]*SdfValue{SdfText(string(chars))})
}
func SdfBtEncode(source,maximum *SdfValue)*SdfValue {
    input:=SdfString(source)
    // Native Go strings can contain arbitrary bytes; malformed imports are traps.
    for i:=0;i<len(input); {
        a:=int(input[i]);i++;width,low,high:=0,0x80,0xbf
        if a<0x80 {} else if a>=0xc2&&a<=0xdf {width=1} else if a>=0xe0&&a<=0xef {width=2;if a==0xe0 {low=0xa0};if a==0xed {high=0x9f}} else if a>=0xf0&&a<=0xf4 {width=3;if a==0xf0 {low=0x90};if a==0xf4 {high=0x8f}} else {return SdfFail()}
        if width>len(input)-i {return SdfFail()}
        for j:=0;j<width;j++ {next:=int(input[i]);i++;lo,hi:=0x80,0xbf;if j==0 {lo=low;hi=high};if next<lo||next>hi {return SdfFail()}}
    }
    n:=uint64(len(input))
    if new(big.Int).SetUint64(n).Cmp(new(big.Int).SetUint64(SdfU64(maximum)))>0{return SdfPack("err",[]*SdfValue{SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(SdfN(fmt.Sprint(n),64,false),maximum)})}
    bytes:=[]byte(input)
    value:=SdfImportBytes(bytes)
    return SdfPack("ok",[]*SdfValue{value})
}
