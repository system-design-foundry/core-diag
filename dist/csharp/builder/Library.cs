using System;
using System.Numerics;
using provenance_runtime;
using static provenance_runtime.SdfProgram;
namespace core_diag;

public static partial class SdfProgram {
internal readonly struct SdfRecord2{public readonly ulong F0;public readonly ulong F1;public SdfRecord2(ulong f0,ulong f1){F0=f0;F1=f1;}public SdfValue Box(){return SdfPackFresh("SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit",new SdfValue[]{SdfN(F0,64,false),SdfN(F1,64,false)});}public static SdfRecord2 Unbox(SdfValue v){SdfCheckShape(v,"SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit",2,false,0,false);return new SdfRecord2(SdfU64(SdfNativeChecked(SdfGet(v,0),"int",64,false)),SdfU64(SdfNativeChecked(SdfGet(v,1),"int",64,false)));}}
internal readonly struct SdfRecord3{public readonly ulong F0;public SdfRecord3(ulong f0){F0=f0;}public SdfValue Box(){return SdfPackFresh("SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset",new SdfValue[]{SdfN(F0,64,false)});}public static SdfRecord3 Unbox(SdfValue v){SdfCheckShape(v,"SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset",1,false,0,false);return new SdfRecord3(SdfU64(SdfNativeChecked(SdfGet(v,0),"int",64,false)));}}
internal readonly struct SdfRecord0{public readonly SdfValue F0;public readonly SdfValue F1;public SdfRecord0(SdfValue f0,SdfValue f1){F0=f0;F1=f1;}public SdfValue Box(){return SdfPackFresh("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",new SdfValue[]{F0,F1});}public static SdfRecord0 Unbox(SdfValue v){SdfCheckShape(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",2,false,0,false);return new SdfRecord0(SdfNativeChecked(SdfGet(v,0),"string",0,false),SdfNativeChecked(SdfGet(v,1),"string",0,false));}}
internal readonly struct SdfRecord1{public readonly SdfValue F0;public readonly SdfValue F1;public SdfRecord1(SdfValue f0,SdfValue f1){F0=f0;F1=f1;}public SdfValue Box(){return SdfPackFresh("SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",new SdfValue[]{F0,F1});}public static SdfRecord1 Unbox(SdfValue v){SdfCheckShape(v,"SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",2,false,0,false);return new SdfRecord1(SdfNativeChecked(SdfGet(v,0),"string",0,false),SdfNativeChecked(SdfGet(v,1),"bytes",0,false));}}
internal readonly struct SdfRecord4{public readonly ulong F0;public readonly ulong F1;public readonly ulong F2;public SdfRecord4(ulong f0,ulong f1,ulong f2){F0=f0;F1=f1;F2=f2;}public SdfValue Box(){return SdfPackFresh("SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",new SdfValue[]{SdfN(F0,64,false),SdfN(F1,64,false),SdfN(F2,64,false)});}public static SdfRecord4 Unbox(SdfValue v){SdfCheckShape(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",3,false,0,false);return new SdfRecord4(SdfU64(SdfNativeChecked(SdfGet(v,0),"int",64,false)),SdfU64(SdfNativeChecked(SdfGet(v,1),"int",64,false)),SdfU64(SdfNativeChecked(SdfGet(v,2),"int",64,false)));}}
internal readonly struct SdfRecord5{public readonly SdfRecord4 F0;public readonly SdfRecord4 F1;public SdfRecord5(SdfRecord4 f0,SdfRecord4 f1){F0=f0;F1=f1;}public SdfValue Box(){return SdfPackFresh("SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",new SdfValue[]{F0.Box(),F1.Box()});}public static SdfRecord5 Unbox(SdfValue v){SdfCheckShape(v,"SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",2,false,0,false);return new SdfRecord5(SdfRecord4.Unbox(SdfGet(v,0)),SdfRecord4.Unbox(SdfGet(v,1)));}}
internal readonly struct SdfRecord6{public readonly SdfValue F0;public readonly ulong F1;public SdfRecord6(SdfValue f0,ulong f1){F0=f0;F1=f1;}public SdfValue Box(){return SdfPackFresh("SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string",new SdfValue[]{F0,SdfN(F1,64,false)});}public static SdfRecord6 Unbox(SdfValue v){SdfCheckShape(v,"SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string",2,false,0,false);return new SdfRecord6(SdfNativeChecked(SdfGet(v,0),"string",0,false),SdfU64(SdfNativeChecked(SdfGet(v,1),"int",64,false)));}}
internal readonly struct SdfRecord7{public readonly SdfValue F0;public readonly ulong F1;public SdfRecord7(SdfValue f0,ulong f1){F0=f0;F1=f1;}public SdfValue Box(){return SdfPackFresh("SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes",new SdfValue[]{F0,SdfN(F1,64,false)});}public static SdfRecord7 Unbox(SdfValue v){SdfCheckShape(v,"SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes",2,false,0,false);return new SdfRecord7(SdfNativeChecked(SdfGet(v,0),"bytes",0,false),SdfU64(SdfNativeChecked(SdfGet(v,1),"int",64,false)));}}
internal static SdfValue SdfSequence0Box(SdfRecord0[] v){var a=new SdfValue[v.Length];for(int i=0;i<a.Length;i++)a[i]=v[i].Box();return SdfPackFresh("sequence",a);}internal static SdfRecord0[] SdfSequence0Unbox(SdfValue v){SdfCheckShape(v,"sequence",0,true,0,false);var a=new SdfRecord0[(int)SdfSequenceLength(v)];for(int i=0;i<a.Length;i++)a[i]=SdfRecord0.Unbox(SdfGet(v,i));return a;}
internal static SdfValue SdfSequence1Box(SdfRecord1[] v){var a=new SdfValue[v.Length];for(int i=0;i<a.Length;i++)a[i]=v[i].Box();return SdfPackFresh("sequence",a);}internal static SdfRecord1[] SdfSequence1Unbox(SdfValue v){SdfCheckShape(v,"sequence",0,true,0,false);var a=new SdfRecord1[(int)SdfSequenceLength(v)];for(int i=0;i<a.Length;i++)a[i]=SdfRecord1.Unbox(SdfGet(v,i));return a;}
internal readonly struct SdfNativeBytesResult{public readonly bool IsOk;public readonly byte[] Value;public readonly SdfValue Error;public SdfNativeBytesResult(bool ok,byte[] value,SdfValue error){IsOk=ok;Value=value;Error=error;}public SdfValue Box(){return IsOk?SdfPackFresh("ok",new[]{SdfBytesFresh(Value)}):SdfPackFresh("err",new[]{Error});}}
internal readonly struct SdfRecord7Result{public readonly bool IsOk;public readonly SdfRecord7 Value;public readonly SdfValue Error;public SdfRecord7Result(bool ok,SdfRecord7 value,SdfValue error){IsOk=ok;Value=value;Error=error;}public SdfValue Box(){return IsOk?SdfPackFresh("ok",new[]{Value.Box()}):SdfPackFresh("err",new[]{Error});}}
public static SdfValue SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(SdfValue v18,SdfValue v19){return SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimitNativeRecord(SdfU64(v18),SdfU64(v19)).Box();}
internal static SdfRecord2 SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimitNativeRecord(ulong n18,ulong n19){// checked non-owning native completion
var t0=n18;
var t1=n19;
var t2=new SdfRecord2(t0,t1);
return t2;
}
public static SdfValue SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(SdfValue v21,SdfValue v22){return SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimitNativeParameters(SdfU64(v21),SdfU64(v22));}
internal static SdfValue SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimitNativeParameters(ulong n21,ulong n22){// checked non-owning native completion
var t0=n21;
var t1=n22;
var t2=new SdfRecord2(t0,t1);
var t3=t2.Box();
var t4=SdfPackFresh("MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit", new SdfValue[]{t3});
return t4;
}
public static SdfValue SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfValue v24){return SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8NativeParameters(SdfU64(v24));}
internal static SdfValue SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8NativeParameters(ulong n24){// checked non-owning native completion
var t0=n24;
var t1=new SdfRecord3(t0);
var t2=t1.Box();
var t3=SdfPackFresh("MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8", new SdfValue[]{t2});
return t3;
}
public static SdfValue SdfFF1_36_E3_17_sdf_2ebyte_5ftext1_18_snapshot(SdfValue v25,SdfValue v26){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v25=SdfKeep(entry,v25);
v26=SdfKeep(entry,v26);
return SdfKeep(entry,SdfNative(new SdfValue[]{v25,v26},new int[]{2,0},(SdfValue[] a)=>{
return SdfBtSnapshot(a[0],a[1]);
}));
});
});}
public static SdfValue SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(SdfValue v28,SdfValue v29){// checked reusable native provider
try{return SdfBtDecode(v28,v29);}catch(Exception e) when(SdfProviderReturn(e,out var SdfReturned)){return SdfReturned;}}
public static SdfValue SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(SdfValue v31,SdfValue v32){// checked reusable native provider
try{return SdfBtEncode(v31,v32);}catch(Exception e) when(SdfProviderReturn(e,out var SdfReturned)){return SdfReturned;}}
public static SdfValue SdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstring(SdfValue v35,SdfValue v36){return SdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstringNativeParameters(SdfNativeBytes.Unbox(v35),SdfU64(v36));}
internal static SdfValue SdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstringNativeParameters(SdfNativeBytes r35,ulong n36){// checked non-owning native completion
var t0=r35;
var t1=SdfByteLength(t0);
var n37=t1;
var n38=(ulong)0UL;
_=n38;
while(true){
var t2=n38;
var t3=n37;
var t4=(t2<t3);
var t5=t4;
if(t5){
var t6=n38;
var t7=n36;
var t8=(t6<=t7);
t5=t8;
}
var t9=t5;
if(!t9){break;}
var t10=r35;
var t11=n38;
var t12=SdfReadByte(t10,t11);
var t13=(t12==(byte)0UL);
if(t13){
var t14=r35.Box();
var t15=SdfN((ulong)0UL,64,false);
var t16=n38;
var t17=SdfN(t16,64,false);
var t18=SdfSlice(t14,t15,t17);
var t19=n36;
var t20=SdfN(t19,64,false);
var t21=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t18,t20);
SdfValue t22;
if(SdfTag(t21)=="ok"){
var v40=SdfGet(t21,0);
var t23=v40;
var t24=n38;
var t25=SdfAdd64(t24,(ulong)1UL);
var t26=new SdfRecord6(t23,t25);
var t27=t26.Box();
var t28=SdfPackFresh("ok", new SdfValue[]{t27});
t22=t28;
}
else if(SdfTag(t21)=="err"){
var v41=SdfGet(t21,0);
var t29=v41;
var t30=SdfPackFresh("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text", new SdfValue[]{t29});
var t31=SdfPackFresh("err", new SdfValue[]{t30});
t22=t31;
}
else{throw new SdfTrap();}
return t22;
}else{
}
var t32=n38;
var t33=SdfAdd64(t32,(ulong)1UL);
n38=t33;
}
var t34=n38;
var t35=new SdfRecord3(t34);
var t36=t35.Box();
var t37=SdfPackFresh("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator", new SdfValue[]{t36});
var t38=SdfPackFresh("err", new SdfValue[]{t37});
return t38;
}
public static SdfValue SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstring(SdfValue v43,SdfValue v44){return SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstringNativeParameters(SdfNativeBytes.Unbox(v43),SdfU64(v44));}
internal static SdfValue SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstringNativeParameters(SdfNativeBytes r43,ulong n44){return SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstringNativeOutcome(r43,n44).Box();}
internal static SdfRecord7Result SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstringNativeOutcome(SdfNativeBytes r43,ulong n44){// checked non-owning native completion
var t0=r43;
var t1=SdfByteLength(t0);
var n45=t1;
var n46=(ulong)0UL;
_=n46;
while(true){
var t2=n46;
var t3=n45;
var t4=(t2<t3);
var t5=t4;
if(t5){
var t6=n46;
var t7=n44;
var t8=(t6<t7);
t5=t8;
}
var t9=t5;
if(!t9){break;}
var t10=r43;
var t11=n46;
var t12=SdfReadByte(t10,t11);
var t13=(t12==(byte)0UL);
if(t13){
var t14=r43.Box();
var t15=SdfN((ulong)0UL,64,false);
var t16=n46;
var t17=SdfN(t16,64,false);
var t18=SdfSlice(t14,t15,t17);
var t19=n46;
var t20=SdfAdd64(t19,(ulong)1UL);
var t21=new SdfRecord7(t18,t20);
return new SdfRecord7Result(true,t21,null);
}else{
}
var t22=n46;
var t23=SdfAdd64(t22,(ulong)1UL);
n46=t23;
}
var t24=n46;
var t25=new SdfRecord3(t24);
var t26=t25.Box();
var t27=SdfPackFresh("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator", new SdfValue[]{t26});
return new SdfRecord7Result(false,default,t27);
}
public static SdfValue SdfFF1_56_E3_17_sdf_2ebyte_5ftext1_127_write_5fnative_5fc_5fstring(SdfValue v49,SdfValue v50){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v49=SdfKeep(entry,v49);
v50=SdfKeep(entry,v50);
return SdfKeep(entry,SdfScope((SdfFrame t0)=>{
var t1=v49;
var t2=SdfBufferLen(t1);
var v51=SdfKeep(t0,SdfMove(t2));
var t3=SdfN(0UL,64,false);
var v52=SdfKeep(t0,SdfMove(t3));
SdfLoop("while",53,()=>{
return SdfScope((SdfFrame t4)=>{
var t5=v52;
var t6=v51;
var t7=SdfOp("Less", t5,t6);
return t7;
});
},()=>{
return SdfScope((SdfFrame t8)=>{
var t21=SdfKeep(t8,SdfScope((SdfFrame t9)=>{
var t10=v49;
var t11=v52;
var t12=SdfRead(t10,t11);
var t13=SdfN(0UL,8,false);
var t14=SdfOp("Equal", t12,t13);
if(SdfTest(t14)){return SdfScope((SdfFrame t15)=>{
var t16=v52;
var t17=SdfPackFresh("SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset", new SdfValue[]{t16});
var t18=SdfPackFresh("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul", new SdfValue[]{t17});
var t19=SdfPackFresh("err", new SdfValue[]{t18});
SdfExit("return",0,t19);
return SdfUnit();
});}
return SdfScope((SdfFrame t20)=>{
return SdfUnit();
});
}));
SdfDrop(t21);
var t22=v52;
var t23=SdfN(1UL,64,false);
var t24=SdfOp("CheckedAdd", t22,t23);
v52=t24;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
var t40=SdfKeep(t0,SdfScope((SdfFrame t25)=>{
var t26=v51;
var t27=SdfN(1UL,64,false);
var t28=SdfOp("CheckedAdd", t26,t27);
var t29=v50;
var t30=SdfOp("Greater", t28,t29);
if(SdfTest(t30)){return SdfScope((SdfFrame t31)=>{
var t32=v51;
var t33=SdfN(1UL,64,false);
var t34=SdfOp("CheckedAdd", t32,t33);
var t35=v50;
var t36=SdfPackFresh("SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit", new SdfValue[]{t34,t35});
var t37=SdfPackFresh("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit", new SdfValue[]{t36});
var t38=SdfPackFresh("err", new SdfValue[]{t37});
SdfExit("return",0,t38);
return SdfUnit();
});}
return SdfScope((SdfFrame t39)=>{
return SdfUnit();
});
}));
SdfDrop(t40);
var t41=v51;
var t42=SdfN(1UL,64,false);
var t43=SdfOp("CheckedAdd", t41,t42);
SdfScope((SdfFrame t44)=>{
var v54=SdfKeep(t44,SdfMove(SdfAlloc(t43,"18446744073709551615")));
var t45=SdfN(0UL,64,false);
var v55=SdfKeep(t44,SdfMove(t45));
SdfLoop("while",56,()=>{
return SdfScope((SdfFrame t46)=>{
var t47=v55;
var t48=v51;
var t49=SdfOp("Less", t47,t48);
return t49;
});
},()=>{
return SdfScope((SdfFrame t50)=>{
var t51=v55;
var t52=v49;
var t53=v55;
var t54=SdfRead(t52,t53);
SdfWrite(v54,t51,t54);
var t55=v55;
var t56=SdfN(1UL,64,false);
var t57=SdfOp("CheckedAdd", t55,t56);
v55=t57;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
var t58=v51;
var t59=SdfN(0UL,8,false);
SdfWrite(v54,t58,t59);
var t71=SdfKeep(t44,SdfScope((SdfFrame t60)=>{
var t63=SdfKeep(t60,SdfScope((SdfFrame t61)=>{
var t62=v50;
return SdfFF1_36_E3_17_sdf_2ebyte_5ftext1_18_snapshot(SdfView(v54,false),t62);
}));
if(SdfTag(t63)=="ok"){return SdfScope((SdfFrame t64)=>{
var v57=SdfKeep(t64,SdfMove(SdfGet(t63,0)));
var t65=v57;
var t66=SdfPackFresh("ok", new SdfValue[]{t65});
return t66;
});}
if(SdfTag(t63)=="err"){return SdfScope((SdfFrame t67)=>{
var v58=SdfKeep(t67,SdfMove(SdfGet(t63,0)));
var t68=v58;
var t69=SdfPackFresh("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit", new SdfValue[]{t68});
var t70=SdfPackFresh("err", new SdfValue[]{t69});
return t70;
});}
return SdfFail();
}));
SdfExit("return",0,t71);
return SdfUnit();
});
return SdfUnit();
}));
});
});}
public static SdfValue SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArg(SdfValue v63,SdfValue v64){return SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArgNativeRecord(v63,v64).Box();}
internal static SdfRecord0 SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArgNativeRecord(SdfValue v63,SdfValue v64){// checked non-owning native completion
var t0=v63;
var t1=v64;
var t2=new SdfRecord0(t0,t1);
return t2;
}
public static SdfValue SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage(SdfValue v70,SdfValue v71,SdfValue v72){return SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessageNativeParameters(v70,v71,SdfSequence0Unbox(v72));}
internal static SdfValue SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessageNativeParameters(SdfValue v70,SdfValue v71,SdfRecord0[] s72){// checked non-owning native completion
var t0=v70;
var t1=v71;
var t2=s72;
var t3=SdfSequence0Box(t2);
var t4=SdfPackFresh("SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message", new SdfValue[]{t0,t1,t3});
return t4;
}
public static SdfValue SdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(SdfValue v77,SdfValue v78){// checked non-owning native completion
var t0=v77;
var t1=v78;
var t2=SdfPackFresh("SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label", new SdfValue[]{t0,t1});
return t2;
}
public static SdfValue SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(SdfValue v83,SdfValue v84){// checked non-owning native completion
var t0=v83;
var t1=v84;
var t2=SdfPackFresh("SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit", new SdfValue[]{t0,t1});
return t2;
}
public static SdfValue SdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(SdfValue v89,SdfValue v90){// checked non-owning native completion
var t0=v89;
var t1=v90;
var t2=SdfPackFresh("SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix", new SdfValue[]{t0,t1});
return t2;
}
public static SdfValue SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(SdfValue v100,SdfValue v101,SdfValue v102,SdfValue v103,SdfValue v104,SdfValue v105,SdfValue v106){// checked non-owning native completion
var t0=v100;
var t1=v101;
var t2=v102;
var t3=v103;
var t4=v104;
var t5=v105;
var t6=v106;
var t7=SdfPackFresh("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic", new SdfValue[]{t0,t1,t2,t3,t4,t5,t6});
return t7;
}
public static SdfValue SdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(SdfValue v110){// checked non-owning native completion
var t0=v110;
var t1=SdfPackFresh("SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet", new SdfValue[]{t0});
return t1;
}
public static SdfValue SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot(SdfValue v115,SdfValue v116){return SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshotNativeRecord(v115,SdfNativeBytes.Unbox(v116)).Box();}
internal static SdfRecord1 SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshotNativeRecord(SdfValue v115,SdfNativeBytes r116){// checked non-owning native completion
var t0=v115;
var t1=r116.Box();
var t2=new SdfRecord1(t0,t1);
return t2;
}
private static SdfValue SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(SdfValue v118){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v118=SdfKeep(entry,v118);
return SdfKeep(entry,SdfScope((SdfFrame t0)=>{
var t1=v118;
var v119=SdfKeep(t0,SdfMove(t1));
var t2=SdfBytes(new SdfValue[]{});
var v120=SdfKeep(t0,SdfMove(t2));
SdfLoop("do",121,()=>{
return SdfScope((SdfFrame t3)=>{
var t4=v119;
var t5=SdfN(0UL,64,false);
var t6=SdfOp("Greater", t4,t5);
return t6;
});
},()=>{
return SdfScope((SdfFrame t7)=>{
var t8=SdfN(48UL,64,false);
var t9=v119;
var t10=SdfN(10UL,64,false);
var t11=SdfOp("CheckedRemainder", t9,t10);
var t12=SdfOp("CheckedAdd", t8,t11);
var t13=SdfConvert(t12,8,false);
var t14=SdfBytes(new SdfValue[]{t13});
var t15=v120;
var t16=SdfConcatBytes(t14,t15);
v120=t16;
var t17=v119;
var t18=SdfN(10UL,64,false);
var t19=SdfOp("CheckedDivide", t17,t18);
v119=t19;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
var t20=v120;
var t21=SdfPackFresh("ok", new SdfValue[]{t20});
return t21;
}));
});
});}
private static SdfValue SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(SdfValue v123){return SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63NativeParameters(v123);}
internal static SdfValue SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63NativeParameters(SdfValue v123){return SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63NativeBytes(v123).Box();}
internal static SdfNativeBytesResult SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63NativeBytes(SdfValue v123){// checked non-owning native completion
var t0=v123;
var t1=SdfN((ulong)18446744073709551615UL,64,false);
var t2=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t0,t1);
SdfValue t3;
if(SdfTag(t2)=="ok"){
var v129=SdfGet(t2,0);
var t4=v129;
t3=t4;
}
else if(SdfTag(t2)=="err"){
var v130=SdfGet(t2,0);
var t5=SdfText("invalid-text");
return new SdfNativeBytesResult(false,null,t5);
}
else{throw new SdfTrap();}
var t6=SdfNativeBytes.Unbox(t3);
var r124=t6;
var t7=new byte[]{(byte)34UL};
var t8=SdfBytesFresh(t7);
var t9=SdfNativeBytes.Unbox(t8);
var r125=t9;
var n126=(ulong)0UL;
_=n126;
while(true){
var t10=n126;
var t11=r124;
var t12=SdfByteLength(t11);
var t13=(t10<t12);
if(!t13){break;}
var t14=r124;
var t15=n126;
var t16=SdfReadByte(t14,t15);
var n128=t16;
var t17=r125.Box();
var t18=n128;
var t19=(t18==(byte)34UL);
SdfValue t20;
if(t19){
var t21=new byte[]{(byte)92UL,(byte)34UL};
var t22=SdfBytesFresh(t21);
t20=t22;
}else{
var t23=n128;
var t24=(t23==(byte)92UL);
SdfValue t25;
if(t24){
var t26=new byte[]{(byte)92UL,(byte)92UL};
var t27=SdfBytesFresh(t26);
t25=t27;
}else{
var t28=n128;
var t29=(t28<(byte)32UL);
SdfValue t30;
if(t29){
var t31=new byte[]{(byte)92UL,(byte)117UL,(byte)48UL,(byte)48UL};
var t32=new byte[]{(byte)48UL,(byte)49UL,(byte)50UL,(byte)51UL,(byte)52UL,(byte)53UL,(byte)54UL,(byte)55UL,(byte)56UL,(byte)57UL,(byte)97UL,(byte)98UL,(byte)99UL,(byte)100UL,(byte)101UL,(byte)102UL};
var t33=SdfBytesFresh(t32);
var t34=n128;
var t35=((ulong)(t34));
var t36=(ulong)SdfDiv64(t35,(ulong)16UL);
var t37=SdfN(t36,64,false);
var t38=SdfN((ulong)1UL,64,false);
var t39=SdfSlice(t33,t37,t38);
var t40=SdfConcatArray(t31,t39);
var t41=new byte[]{(byte)48UL,(byte)49UL,(byte)50UL,(byte)51UL,(byte)52UL,(byte)53UL,(byte)54UL,(byte)55UL,(byte)56UL,(byte)57UL,(byte)97UL,(byte)98UL,(byte)99UL,(byte)100UL,(byte)101UL,(byte)102UL};
var t42=SdfBytesFresh(t41);
var t43=n128;
var t44=((ulong)(t43));
var t45=(ulong)SdfRem64(t44,(ulong)16UL);
var t46=SdfN(t45,64,false);
var t47=SdfN((ulong)1UL,64,false);
var t48=SdfSlice(t42,t46,t47);
var t49=SdfConcatArray(t40,t48);
var t50=SdfBytesFresh(t49);
t30=t50;
}else{
var t51=n128;
var t52=new byte[]{t51};
var t53=SdfBytesFresh(t52);
t30=t53;
}
t25=t30;
}
t20=t25;
}
var t54=SdfConcatArray(t17,t20);
var t55=SdfBytesFresh(t54);
var t56=SdfNativeBytes.Unbox(t55);
r125=t56;
var t57=n126;
var t58=SdfAdd64(t57,(ulong)1UL);
n126=t58;
}
var t59=r125.Box();
var t60=new byte[]{(byte)34UL};
var t61=SdfConcatArray(t59,t60);
return new SdfNativeBytesResult(true,t61,null);
}
private static SdfValue SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_75(SdfValue v135,SdfValue v136){// checked non-owning native completion
var t0=v135;
var t1=v136;
var t2=SdfPackFresh("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", new SdfValue[]{t0,t1});
return t2;
}
private static SdfValue SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(SdfValue v138,SdfValue v139){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v138=SdfKeep(entry,v138);
v139=SdfKeep(entry,v139);
return SdfKeep(entry,SdfScope((SdfFrame t0)=>{
var t12=SdfKeep(t0,SdfScope((SdfFrame t1)=>{
var t2=v138;
var t3=SdfGet(t2,3);
var t4=SdfNone();
var t5=SdfOp("Equal", t3,t4);
if(SdfTest(t5)){return SdfScope((SdfFrame t6)=>{
var t7=v138;
var t8=SdfNone();
var t9=SdfPackFresh("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", new SdfValue[]{t7,t8});
var t10=SdfPackFresh("ok", new SdfValue[]{t9});
SdfExit("return",0,t10);
return SdfUnit();
});}
return SdfScope((SdfFrame t11)=>{
return SdfUnit();
});
}));
SdfDrop(t12);
var t13=v139;
SdfEach(t13,141,(SdfValue t14)=>{
return SdfScope((SdfFrame t15)=>{
var v140=SdfKeep(t15,SdfMove(t14));
var t133=SdfKeep(t15,SdfScope((SdfFrame t16)=>{
var t17=v140;
var t18=SdfGet(t17,0);
var t19=v138;
var t20=SdfGet(t19,0);
var t21=SdfOp("Equal", t18,t20);
if(SdfTest(t21)){return SdfScope((SdfFrame t22)=>{
var t23=v140;
var t24=SdfGet(t23,1);
var v142=SdfKeep(t22,SdfMove(t24));
var t39=SdfKeep(t22,SdfScope((SdfFrame t25)=>{
var t26=v138;
var t27=SdfGet(t26,0);
var t28=v142;
var t29=v138;
var t30=SdfGet(t29,1);
var t31=v138;
var t32=SdfGet(t31,2);
var t33=provenance.SdfProgram.SdfFF1_51_E3_16_sdf_2eprovenance9_0_2e2_2e015_text_5flocation(t27,t28,t30,t32);
if(SdfTag(t33)=="ok"){return SdfScope((SdfFrame t34)=>{
var v150=SdfKeep(t34,SdfMove(SdfGet(t33,0)));
var t35=v150;
return t35;
});}
if(SdfTag(t33)=="err"){return SdfScope((SdfFrame t36)=>{
var v151=SdfKeep(t36,SdfMove(SdfGet(t33,0)));
var t37=v151;
var t38=SdfPackFresh("err", new SdfValue[]{t37});
SdfExit("return",0,t38);
return SdfUnit();
});}
return SdfFail();
}));
var v143=SdfKeep(t22,SdfMove(t39));
var t50=SdfKeep(t22,SdfScope((SdfFrame t40)=>{
var t41=v143;
var t42=SdfGet(t41,4);
var t43=v138;
var t44=SdfGet(t43,4);
var t45=SdfOp("NotEqual", t42,t44);
if(SdfTest(t45)){return SdfScope((SdfFrame t46)=>{
var t47=SdfText("source-snapshot-mismatch");
var t48=SdfPackFresh("err", new SdfValue[]{t47});
SdfExit("return",0,t48);
return SdfUnit();
});}
return SdfScope((SdfFrame t49)=>{
return SdfUnit();
});
}));
SdfDrop(t50);
var t51=SdfN(0UL,64,false);
var v145=SdfKeep(t22,SdfMove(t51));
var t52=v138;
var t53=SdfGet(t52,1);
var v146=SdfKeep(t22,SdfMove(t53));
var t54=SdfN(0UL,64,false);
var v149=t54;
SdfLoop("counted",147,()=>{
return SdfScope((SdfFrame t55)=>{
var t56=v149;
var t57=v138;
var t58=SdfGet(t57,1);
var t59=SdfOp("Less", t56,t58);
return t59;
});
},()=>{
return SdfScope((SdfFrame t60)=>{
var t72=SdfKeep(t60,SdfScope((SdfFrame t61)=>{
var t62=v142;
var t63=v149;
var t64=SdfRead(t62,t63);
var t65=SdfN(10UL,8,false);
var t66=SdfOp("Equal", t64,t65);
if(SdfTest(t66)){return SdfScope((SdfFrame t67)=>{
var t68=v149;
var t69=SdfN(1UL,64,false);
var t70=SdfOp("CheckedAdd", t68,t69);
v145=t70;
return SdfUnit();
});}
return SdfScope((SdfFrame t71)=>{
return SdfUnit();
});
}));
SdfDrop(t72);
return SdfUnit();
});
},()=>{
v149=SdfOp("CheckedAdd",new SdfValue[]{v149,SdfN("1",64,false)});return SdfUnit();
});
SdfLoop("while",148,()=>{
return SdfScope((SdfFrame t73)=>{
var t84=SdfKeep(t73,SdfScope((SdfFrame t74)=>{
var t75=v146;
var t76=v142;
var t77=SdfBufferLen(t76);
var t78=SdfOp("Less", t75,t77);
if(!SdfTest(t78)){return t78;}
var t79=v142;
var t80=v146;
var t81=SdfRead(t79,t80);
var t82=SdfN(10UL,8,false);
var t83=SdfOp("NotEqual", t81,t82);
return t83;
}));
return t84;
});
},()=>{
return SdfScope((SdfFrame t85)=>{
var t86=v146;
var t87=SdfN(1UL,64,false);
var t88=SdfOp("CheckedAdd", t86,t87);
v146=t88;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
var t113=SdfKeep(t22,SdfScope((SdfFrame t89)=>{
var t107=SdfKeep(t89,SdfScope((SdfFrame t90)=>{
var t91=v146;
var t92=v142;
var t93=SdfBufferLen(t92);
var t94=SdfOp("Less", t91,t93);
if(!SdfTest(t94)){return t94;}
var t106=SdfKeep(t90,SdfScope((SdfFrame t95)=>{
var t96=v146;
var t97=v145;
var t98=SdfOp("Greater", t96,t97);
if(!SdfTest(t98)){return t98;}
var t99=v142;
var t100=v146;
var t101=SdfN(1UL,64,false);
var t102=SdfOp("CheckedSubtract", t100,t101);
var t103=SdfRead(t99,t102);
var t104=SdfN(13UL,8,false);
var t105=SdfOp("Equal", t103,t104);
return t105;
}));
return t106;
}));
if(SdfTest(t107)){return SdfScope((SdfFrame t108)=>{
var t109=v146;
var t110=SdfN(1UL,64,false);
var t111=SdfOp("CheckedSubtract", t109,t110);
v146=t111;
return SdfUnit();
});}
return SdfScope((SdfFrame t112)=>{
return SdfUnit();
});
}));
SdfDrop(t113);
var t126=SdfKeep(t22,SdfScope((SdfFrame t114)=>{
var t115=v138;
var t116=SdfGet(t115,0);
var t117=v142;
var t118=v145;
var t119=v146;
var t120=provenance.SdfProgram.SdfFF1_51_E3_16_sdf_2eprovenance9_0_2e2_2e015_text_5flocation(t116,t117,t118,t119);
if(SdfTag(t120)=="ok"){return SdfScope((SdfFrame t121)=>{
var v152=SdfKeep(t121,SdfMove(SdfGet(t120,0)));
var t122=v152;
return t122;
});}
if(SdfTag(t120)=="err"){return SdfScope((SdfFrame t123)=>{
var v153=SdfKeep(t123,SdfMove(SdfGet(t120,0)));
var t124=v153;
var t125=SdfPackFresh("err", new SdfValue[]{t124});
SdfExit("return",0,t125);
return SdfUnit();
});}
return SdfFail();
}));
var v144=SdfKeep(t22,SdfMove(t126));
var t127=v143;
var t128=v144;
var t129=SdfPackFresh("some", new SdfValue[]{t128});
var t130=SdfPackFresh("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", new SdfValue[]{t127,t129});
var t131=SdfPackFresh("ok", new SdfValue[]{t130});
SdfExit("return",0,t131);
return SdfUnit();
});}
return SdfScope((SdfFrame t132)=>{
return SdfUnit();
});
}));
SdfDrop(t133);
return SdfUnit();
});
});
var t134=v138;
var t135=SdfNone();
var t136=SdfPackFresh("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", new SdfValue[]{t134,t135});
var t137=SdfPackFresh("ok", new SdfValue[]{t136});
return t137;
}));
});
});}
private static SdfValue SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(SdfValue v155){return SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95NativeParameters(SdfRecord4.Unbox(v155));}
internal static SdfValue SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95NativeParameters(SdfRecord4 r155){return SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95NativeBytes(r155).Box();}
internal static SdfNativeBytesResult SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95NativeBytes(SdfRecord4 r155){// checked non-owning native completion
var t0=new byte[]{(byte)123UL};
var t1=new byte[]{(byte)34UL,(byte)111UL,(byte)102UL,(byte)102UL,(byte)115UL,(byte)101UL,(byte)116UL,(byte)34UL,(byte)58UL};
var t2=SdfConcatArray(t0,t1);
var t3=r155;
var t4=t3.F0;
var t5=SdfN(t4,64,false);
var t6=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t5);
SdfValue t7;
if(SdfTag(t6)=="ok"){
var v156=SdfGet(t6,0);
var t8=v156;
t7=t8;
}
else if(SdfTag(t6)=="err"){
var v157=SdfGet(t6,0);
var t9=v157;
return new SdfNativeBytesResult(false,null,t9);
}
else{throw new SdfTrap();}
var t10=SdfConcatArray(t2,t7);
var t11=new byte[]{(byte)44UL};
var t12=SdfConcatArray(t10,t11);
var t13=new byte[]{(byte)34UL,(byte)108UL,(byte)105UL,(byte)110UL,(byte)101UL,(byte)34UL,(byte)58UL};
var t14=SdfConcatArray(t12,t13);
var t15=r155;
var t16=t15.F1;
var t17=SdfN(t16,64,false);
var t18=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t17);
SdfValue t19;
if(SdfTag(t18)=="ok"){
var v158=SdfGet(t18,0);
var t20=v158;
t19=t20;
}
else if(SdfTag(t18)=="err"){
var v159=SdfGet(t18,0);
var t21=v159;
return new SdfNativeBytesResult(false,null,t21);
}
else{throw new SdfTrap();}
var t22=SdfConcatArray(t14,t19);
var t23=new byte[]{(byte)44UL};
var t24=SdfConcatArray(t22,t23);
var t25=new byte[]{(byte)34UL,(byte)99UL,(byte)111UL,(byte)108UL,(byte)117UL,(byte)109UL,(byte)110UL,(byte)34UL,(byte)58UL};
var t26=SdfConcatArray(t24,t25);
var t27=r155;
var t28=t27.F2;
var t29=SdfN(t28,64,false);
var t30=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t29);
SdfValue t31;
if(SdfTag(t30)=="ok"){
var v160=SdfGet(t30,0);
var t32=v160;
t31=t32;
}
else if(SdfTag(t30)=="err"){
var v161=SdfGet(t30,0);
var t33=v161;
return new SdfNativeBytesResult(false,null,t33);
}
else{throw new SdfTrap();}
var t34=SdfConcatArray(t26,t31);
var t35=new byte[]{(byte)125UL};
var t36=SdfConcatArray(t34,t35);
return new SdfNativeBytesResult(true,t36,null);
}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(SdfValue v163,SdfValue v164){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103NativeParameters(v163,SdfSequence1Unbox(v164));}
internal static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103NativeParameters(SdfValue v163,SdfRecord1[] s164){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103NativeBytes(v163,s164).Box();}
internal static SdfNativeBytesResult SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103NativeBytes(SdfValue v163,SdfRecord1[] s164){// checked non-owning native completion
var t0=v163;
var t1=s164;
var t2=SdfSequence1Box(t1);
var t3=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(t0,t2);
SdfValue t4;
if(SdfTag(t3)=="ok"){
var v166=SdfGet(t3,0);
var t5=v166;
t4=t5;
}
else if(SdfTag(t3)=="err"){
var v167=SdfGet(t3,0);
var t6=v167;
return new SdfNativeBytesResult(false,null,t6);
}
else{throw new SdfTrap();}
var v165=SdfKeep(null,SdfMove(t4));
var t7=new byte[]{(byte)123UL};
var t8=new byte[]{(byte)34UL,(byte)115UL,(byte)111UL,(byte)117UL,(byte)114UL,(byte)99UL,(byte)101UL,(byte)34UL,(byte)58UL};
var t9=SdfConcatArray(t7,t8);
var t10=v165;
var t11=SdfGet(t10,0);
var t12=SdfGet(t11,0);
var t13=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63NativeBytes(t12);
byte[] t14;
if(t13.IsOk){
SdfValue c168=null;_=c168;
var b168=t13.Value;
var t15=b168;
t14=t15;
}
else if(!t13.IsOk){
var v169=t13.Error;
var t16=v169;
return new SdfNativeBytesResult(false,null,t16);
}
else{throw new SdfTrap();}
var t17=SdfConcatArray(t9,t14);
var t18=new byte[]{(byte)44UL};
var t19=SdfConcatArray(t17,t18);
var t20=new byte[]{(byte)34UL,(byte)115UL,(byte)116UL,(byte)97UL,(byte)114UL,(byte)116UL,(byte)34UL,(byte)58UL};
var t21=SdfConcatArray(t19,t20);
var t22=v165;
var t23=SdfGet(t22,0);
var t24=SdfGet(t23,1);
var t25=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t24);
SdfValue t26;
if(SdfTag(t25)=="ok"){
var v170=SdfGet(t25,0);
var t27=v170;
t26=t27;
}
else if(SdfTag(t25)=="err"){
var v171=SdfGet(t25,0);
var t28=v171;
return new SdfNativeBytesResult(false,null,t28);
}
else{throw new SdfTrap();}
var t29=SdfConcatArray(t21,t26);
var t30=new byte[]{(byte)44UL};
var t31=SdfConcatArray(t29,t30);
var t32=new byte[]{(byte)34UL,(byte)101UL,(byte)110UL,(byte)100UL,(byte)34UL,(byte)58UL};
var t33=SdfConcatArray(t31,t32);
var t34=v165;
var t35=SdfGet(t34,0);
var t36=SdfGet(t35,2);
var t37=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t36);
SdfValue t38;
if(SdfTag(t37)=="ok"){
var v172=SdfGet(t37,0);
var t39=v172;
t38=t39;
}
else if(SdfTag(t37)=="err"){
var v173=SdfGet(t37,0);
var t40=v173;
return new SdfNativeBytesResult(false,null,t40);
}
else{throw new SdfTrap();}
var t41=SdfConcatArray(t33,t38);
var t42=new byte[]{(byte)44UL};
var t43=SdfConcatArray(t41,t42);
var t44=new byte[]{(byte)34UL,(byte)116UL,(byte)101UL,(byte)120UL,(byte)116UL,(byte)34UL,(byte)58UL};
var t45=SdfConcatArray(t43,t44);
var t46=v165;
var t47=SdfGet(t46,0);
var t48=SdfGet(t47,3);
SdfValue t49;
if(SdfTag(t48)=="some"){
var v174=SdfGet(t48,0);
var t50=new byte[]{(byte)123UL};
var t51=new byte[]{(byte)34UL,(byte)115UL,(byte)116UL,(byte)97UL,(byte)114UL,(byte)116UL,(byte)34UL,(byte)58UL};
var t52=SdfConcatArray(t50,t51);
var t53=v174;
var t54=SdfGet(t53,0);
var t55=SdfRecord4.Unbox(t54);
var t56=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95NativeBytes(t55);
byte[] t57;
if(t56.IsOk){
SdfValue c175=null;_=c175;
var b175=t56.Value;
var t58=b175;
t57=t58;
}
else if(!t56.IsOk){
var v176=t56.Error;
var t59=v176;
return new SdfNativeBytesResult(false,null,t59);
}
else{throw new SdfTrap();}
var t60=SdfConcatArray(t52,t57);
var t61=new byte[]{(byte)44UL};
var t62=SdfConcatArray(t60,t61);
var t63=new byte[]{(byte)34UL,(byte)101UL,(byte)110UL,(byte)100UL,(byte)34UL,(byte)58UL};
var t64=SdfConcatArray(t62,t63);
var t65=v174;
var t66=SdfGet(t65,1);
var t67=SdfRecord4.Unbox(t66);
var t68=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95NativeBytes(t67);
byte[] t69;
if(t68.IsOk){
SdfValue c177=null;_=c177;
var b177=t68.Value;
var t70=b177;
t69=t70;
}
else if(!t68.IsOk){
var v178=t68.Error;
var t71=v178;
return new SdfNativeBytesResult(false,null,t71);
}
else{throw new SdfTrap();}
var t72=SdfConcatArray(t64,t69);
var t73=new byte[]{(byte)125UL};
var t74=SdfConcatArray(t72,t73);
var t75=SdfBytesFresh(t74);
t49=t75;
}
else if(SdfTag(t48)=="none"){
var t76=new byte[]{(byte)110UL,(byte)117UL,(byte)108UL,(byte)108UL};
var t77=SdfBytesFresh(t76);
t49=t77;
}
else{throw new SdfTrap();}
var t78=SdfConcatArray(t45,t49);
var t79=new byte[]{(byte)44UL};
var t80=SdfConcatArray(t78,t79);
var t81=new byte[]{(byte)34UL,(byte)115UL,(byte)111UL,(byte)117UL,(byte)114UL,(byte)99UL,(byte)101UL,(byte)95UL,(byte)108UL,(byte)105UL,(byte)110UL,(byte)101UL,(byte)34UL,(byte)58UL};
var t82=SdfConcatArray(t80,t81);
var t83=v165;
var t84=SdfGet(t83,1);
SdfValue t85;
if(SdfTag(t84)=="some"){
var v179=SdfGet(t84,0);
var t86=v179;
var t87=SdfGet(t86,4);
var t88=SdfN((ulong)18446744073709551615UL,64,false);
var t89=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t87,t88);
SdfValue t90;
if(SdfTag(t89)=="ok"){
var v180=SdfGet(t89,0);
var t91=v180;
t90=t91;
}
else if(SdfTag(t89)=="err"){
var v181=SdfGet(t89,0);
var t92=SdfText("invalid-text");
return new SdfNativeBytesResult(false,null,t92);
}
else{throw new SdfTrap();}
var t93=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63NativeBytes(t90);
byte[] t94;
if(t93.IsOk){
SdfValue c182=null;_=c182;
var b182=t93.Value;
var t95=b182;
t94=t95;
}
else if(!t93.IsOk){
var v183=t93.Error;
var t96=v183;
return new SdfNativeBytesResult(false,null,t96);
}
else{throw new SdfTrap();}
var t97=SdfBytesFresh(t94);
t85=t97;
}
else if(SdfTag(t84)=="none"){
var t98=new byte[]{(byte)110UL,(byte)117UL,(byte)108UL,(byte)108UL};
var t99=SdfBytesFresh(t98);
t85=t99;
}
else{throw new SdfTrap();}
var t100=SdfConcatArray(t82,t85);
var t101=new byte[]{(byte)125UL};
var t102=SdfConcatArray(t100,t101);
return new SdfNativeBytesResult(true,t102,null);
}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125(SdfValue v185,SdfValue v186){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125NativeParameters(SdfRecord0.Unbox(v185),SdfSequence1Unbox(v186));}
internal static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125NativeParameters(SdfRecord0 r185,SdfRecord1[] s186){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125NativeBytes(r185,s186).Box();}
internal static SdfNativeBytesResult SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125NativeBytes(SdfRecord0 r185,SdfRecord1[] s186){// checked non-owning native completion
var t0=new byte[]{(byte)123UL};
var t1=new byte[]{(byte)34UL,(byte)110UL,(byte)97UL,(byte)109UL,(byte)101UL,(byte)34UL,(byte)58UL};
var t2=SdfConcatArray(t0,t1);
var t3=r185;
var t4=t3.F0;
var t5=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63NativeBytes(t4);
byte[] t6;
if(t5.IsOk){
SdfValue c187=null;_=c187;
var b187=t5.Value;
var t7=b187;
t6=t7;
}
else if(!t5.IsOk){
var v188=t5.Error;
var t8=v188;
return new SdfNativeBytesResult(false,null,t8);
}
else{throw new SdfTrap();}
var t9=SdfConcatArray(t2,t6);
var t10=new byte[]{(byte)44UL};
var t11=SdfConcatArray(t9,t10);
var t12=new byte[]{(byte)34UL,(byte)118UL,(byte)97UL,(byte)108UL,(byte)117UL,(byte)101UL,(byte)34UL,(byte)58UL};
var t13=SdfConcatArray(t11,t12);
var t14=r185;
var t15=t14.F1;
var t16=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63NativeBytes(t15);
byte[] t17;
if(t16.IsOk){
SdfValue c189=null;_=c189;
var b189=t16.Value;
var t18=b189;
t17=t18;
}
else if(!t16.IsOk){
var v190=t16.Error;
var t19=v190;
return new SdfNativeBytesResult(false,null,t19);
}
else{throw new SdfTrap();}
var t20=SdfConcatArray(t13,t17);
var t21=new byte[]{(byte)125UL};
var t22=SdfConcatArray(t20,t21);
return new SdfNativeBytesResult(true,t22,null);
}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(SdfValue v192,SdfValue v193){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v192=SdfKeep(entry,v192);
v193=SdfKeep(entry,v193);
return SdfKeep(entry,SdfScope((SdfFrame t0)=>{
var t127=SdfKeep(t0,SdfScope((SdfFrame t1)=>{
var t126=SdfKeep(t1,SdfScope((SdfFrame t2)=>{
var t123=SdfKeep(t2,SdfScope((SdfFrame t3)=>{
var t84=SdfKeep(t3,SdfScope((SdfFrame t4)=>{
var t70=SdfKeep(t4,SdfScope((SdfFrame t5)=>{
var t67=SdfKeep(t5,SdfScope((SdfFrame t6)=>{
var t46=SdfKeep(t6,SdfScope((SdfFrame t7)=>{
var t38=SdfKeep(t7,SdfScope((SdfFrame t8)=>{
var t35=SdfKeep(t8,SdfScope((SdfFrame t9)=>{
var t10=SdfN(123UL,8,false);
var t11=SdfBytes(new SdfValue[]{t10});
var t12=SdfN(34UL,8,false);
var t13=SdfN(102UL,8,false);
var t14=SdfN(97UL,8,false);
var t15=SdfN(108UL,8,false);
var t16=SdfN(108UL,8,false);
var t17=SdfN(98UL,8,false);
var t18=SdfN(97UL,8,false);
var t19=SdfN(99UL,8,false);
var t20=SdfN(107UL,8,false);
var t21=SdfN(34UL,8,false);
var t22=SdfN(58UL,8,false);
var t23=SdfBytes(new SdfValue[]{t12,t13,t14,t15,t16,t17,t18,t19,t20,t21,t22});
var t24=SdfConcatBytes(t11,t23);
var t34=SdfKeep(t9,SdfScope((SdfFrame t25)=>{
var t26=v192;
var t27=SdfGet(t26,0);
var t28=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t27);
if(SdfTag(t28)=="ok"){return SdfScope((SdfFrame t29)=>{
var v194=SdfKeep(t29,SdfMove(SdfGet(t28,0)));
var t30=v194;
return t30;
});}
if(SdfTag(t28)=="err"){return SdfScope((SdfFrame t31)=>{
var v195=SdfKeep(t31,SdfMove(SdfGet(t28,0)));
var t32=v195;
var t33=SdfPackFresh("err", new SdfValue[]{t32});
SdfExit("return",0,t33);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t24,t34);
}));
var t36=SdfN(44UL,8,false);
var t37=SdfBytes(new SdfValue[]{t36});
return SdfConcatBytes(t35,t37);
}));
var t39=SdfN(34UL,8,false);
var t40=SdfN(107UL,8,false);
var t41=SdfN(101UL,8,false);
var t42=SdfN(121UL,8,false);
var t43=SdfN(34UL,8,false);
var t44=SdfN(58UL,8,false);
var t45=SdfBytes(new SdfValue[]{t39,t40,t41,t42,t43,t44});
return SdfConcatBytes(t38,t45);
}));
var t66=SdfKeep(t6,SdfScope((SdfFrame t47)=>{
var t48=v192;
var t49=SdfGet(t48,1);
if(SdfTag(t49)=="some"){return SdfScope((SdfFrame t50)=>{
var v196=SdfKeep(t50,SdfMove(SdfGet(t49,0)));
var t59=SdfKeep(t50,SdfScope((SdfFrame t51)=>{
var t52=v196;
var t53=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t52);
if(SdfTag(t53)=="ok"){return SdfScope((SdfFrame t54)=>{
var v197=SdfKeep(t54,SdfMove(SdfGet(t53,0)));
var t55=v197;
return t55;
});}
if(SdfTag(t53)=="err"){return SdfScope((SdfFrame t56)=>{
var v198=SdfKeep(t56,SdfMove(SdfGet(t53,0)));
var t57=v198;
var t58=SdfPackFresh("err", new SdfValue[]{t57});
SdfExit("return",0,t58);
return SdfUnit();
});}
return SdfFail();
}));
return t59;
});}
if(SdfTag(t49)=="none"){return SdfScope((SdfFrame t60)=>{
var t61=SdfN(110UL,8,false);
var t62=SdfN(117UL,8,false);
var t63=SdfN(108UL,8,false);
var t64=SdfN(108UL,8,false);
var t65=SdfBytes(new SdfValue[]{t61,t62,t63,t64});
return t65;
});}
return SdfFail();
}));
return SdfConcatBytes(t46,t66);
}));
var t68=SdfN(44UL,8,false);
var t69=SdfBytes(new SdfValue[]{t68});
return SdfConcatBytes(t67,t69);
}));
var t71=SdfN(34UL,8,false);
var t72=SdfN(97UL,8,false);
var t73=SdfN(114UL,8,false);
var t74=SdfN(103UL,8,false);
var t75=SdfN(117UL,8,false);
var t76=SdfN(109UL,8,false);
var t77=SdfN(101UL,8,false);
var t78=SdfN(110UL,8,false);
var t79=SdfN(116UL,8,false);
var t80=SdfN(115UL,8,false);
var t81=SdfN(34UL,8,false);
var t82=SdfN(58UL,8,false);
var t83=SdfBytes(new SdfValue[]{t71,t72,t73,t74,t75,t76,t77,t78,t79,t80,t81,t82});
return SdfConcatBytes(t70,t83);
}));
var t122=SdfKeep(t3,SdfScope((SdfFrame t85)=>{
return SdfScope((SdfFrame t86)=>{
var t87=SdfN(91UL,8,false);
var t88=SdfBytes(new SdfValue[]{t87});
var v199=SdfKeep(t86,SdfMove(t88));
var t89=SdfBool(true);
var v202=SdfKeep(t86,SdfMove(t89));
var t90=v192;
var t91=SdfGet(t90,2);
SdfEach(t91,201,(SdfValue t92)=>{
return SdfScope((SdfFrame t93)=>{
var v200=SdfKeep(t93,SdfMove(t92));
var t116=SdfKeep(t93,SdfScope((SdfFrame t94)=>{
var t105=SdfKeep(t94,SdfScope((SdfFrame t95)=>{
var t96=v199;
var t104=SdfKeep(t95,SdfScope((SdfFrame t97)=>{
var t98=v202;
if(SdfTest(t98)){return SdfScope((SdfFrame t99)=>{
var t100=SdfBytes(new SdfValue[]{});
return t100;
});}
return SdfScope((SdfFrame t101)=>{
var t102=SdfN(44UL,8,false);
var t103=SdfBytes(new SdfValue[]{t102});
return t103;
});
}));
return SdfConcatBytes(t96,t104);
}));
var t115=SdfKeep(t94,SdfScope((SdfFrame t106)=>{
var t107=v200;
var t108=v193;
var t109=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125(t107,t108);
if(SdfTag(t109)=="ok"){return SdfScope((SdfFrame t110)=>{
var v203=SdfKeep(t110,SdfMove(SdfGet(t109,0)));
var t111=v203;
return t111;
});}
if(SdfTag(t109)=="err"){return SdfScope((SdfFrame t112)=>{
var v204=SdfKeep(t112,SdfMove(SdfGet(t109,0)));
var t113=v204;
var t114=SdfPackFresh("err", new SdfValue[]{t113});
SdfExit("return",0,t114);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t105,t115);
}));
v199=t116;
var t117=SdfBool(false);
v202=t117;
return SdfUnit();
});
});
var t118=v199;
var t119=SdfN(93UL,8,false);
var t120=SdfBytes(new SdfValue[]{t119});
var t121=SdfConcatBytes(t118,t120);
return t121;
});
}));
return SdfConcatBytes(t84,t122);
}));
var t124=SdfN(125UL,8,false);
var t125=SdfBytes(new SdfValue[]{t124});
return SdfConcatBytes(t123,t125);
}));
return SdfPackFresh("ok", new SdfValue[]{t126});
}));
return t127;
}));
});
});}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146(SdfValue v206,SdfValue v207){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146NativeParameters(v206,SdfSequence1Unbox(v207));}
internal static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146NativeParameters(SdfValue v206,SdfRecord1[] s207){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146NativeBytes(v206,s207).Box();}
internal static SdfNativeBytesResult SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146NativeBytes(SdfValue v206,SdfRecord1[] s207){// checked non-owning native completion
var t0=new byte[]{(byte)123UL};
var t1=new byte[]{(byte)34UL,(byte)108UL,(byte)111UL,(byte)99UL,(byte)97UL,(byte)116UL,(byte)105UL,(byte)111UL,(byte)110UL,(byte)34UL,(byte)58UL};
var t2=SdfConcatArray(t0,t1);
var t3=v206;
var t4=SdfGet(t3,0);
var t5=s207;
var t6=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103NativeBytes(t4,t5);
byte[] t7;
if(t6.IsOk){
SdfValue c208=null;_=c208;
var b208=t6.Value;
var t8=b208;
t7=t8;
}
else if(!t6.IsOk){
var v209=t6.Error;
var t9=v209;
return new SdfNativeBytesResult(false,null,t9);
}
else{throw new SdfTrap();}
var t10=SdfConcatArray(t2,t7);
var t11=new byte[]{(byte)44UL};
var t12=SdfConcatArray(t10,t11);
var t13=new byte[]{(byte)34UL,(byte)109UL,(byte)101UL,(byte)115UL,(byte)115UL,(byte)97UL,(byte)103UL,(byte)101UL,(byte)34UL,(byte)58UL};
var t14=SdfConcatArray(t12,t13);
var t15=v206;
var t16=SdfGet(t15,1);
SdfValue t17;
if(SdfTag(t16)=="some"){
var v210=SdfGet(t16,0);
var t18=v210;
var t19=s207;
var t20=SdfSequence1Box(t19);
var t21=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t18,t20);
SdfValue t22;
if(SdfTag(t21)=="ok"){
var v211=SdfGet(t21,0);
var t23=v211;
t22=t23;
}
else if(SdfTag(t21)=="err"){
var v212=SdfGet(t21,0);
var t24=v212;
return new SdfNativeBytesResult(false,null,t24);
}
else{throw new SdfTrap();}
t17=t22;
}
else if(SdfTag(t16)=="none"){
var t25=new byte[]{(byte)110UL,(byte)117UL,(byte)108UL,(byte)108UL};
var t26=SdfBytesFresh(t25);
t17=t26;
}
else{throw new SdfTrap();}
var t27=SdfConcatArray(t14,t17);
var t28=new byte[]{(byte)125UL};
var t29=SdfConcatArray(t27,t28);
return new SdfNativeBytesResult(true,t29,null);
}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154(SdfValue v214,SdfValue v215){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154NativeParameters(v214,SdfSequence1Unbox(v215));}
internal static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154NativeParameters(SdfValue v214,SdfRecord1[] s215){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154NativeBytes(v214,s215).Box();}
internal static SdfNativeBytesResult SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154NativeBytes(SdfValue v214,SdfRecord1[] s215){// checked non-owning native completion
var t0=new byte[]{(byte)123UL};
var t1=new byte[]{(byte)34UL,(byte)108UL,(byte)111UL,(byte)99UL,(byte)97UL,(byte)116UL,(byte)105UL,(byte)111UL,(byte)110UL,(byte)34UL,(byte)58UL};
var t2=SdfConcatArray(t0,t1);
var t3=v214;
var t4=SdfGet(t3,0);
var t5=s215;
var t6=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103NativeBytes(t4,t5);
byte[] t7;
if(t6.IsOk){
SdfValue c216=null;_=c216;
var b216=t6.Value;
var t8=b216;
t7=t8;
}
else if(!t6.IsOk){
var v217=t6.Error;
var t9=v217;
return new SdfNativeBytesResult(false,null,t9);
}
else{throw new SdfTrap();}
var t10=SdfConcatArray(t2,t7);
var t11=new byte[]{(byte)44UL};
var t12=SdfConcatArray(t10,t11);
var t13=new byte[]{(byte)34UL,(byte)114UL,(byte)101UL,(byte)112UL,(byte)108UL,(byte)97UL,(byte)99UL,(byte)101UL,(byte)109UL,(byte)101UL,(byte)110UL,(byte)116UL,(byte)34UL,(byte)58UL};
var t14=SdfConcatArray(t12,t13);
var t15=v214;
var t16=SdfGet(t15,1);
var t17=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63NativeBytes(t16);
byte[] t18;
if(t17.IsOk){
SdfValue c218=null;_=c218;
var b218=t17.Value;
var t19=b218;
t18=t19;
}
else if(!t17.IsOk){
var v219=t17.Error;
var t20=v219;
return new SdfNativeBytesResult(false,null,t20);
}
else{throw new SdfTrap();}
var t21=SdfConcatArray(t14,t18);
var t22=new byte[]{(byte)125UL};
var t23=SdfConcatArray(t21,t22);
return new SdfNativeBytesResult(true,t23,null);
}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161(SdfValue v221,SdfValue v222){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v221=SdfKeep(entry,v221);
v222=SdfKeep(entry,v222);
return SdfKeep(entry,SdfScope((SdfFrame t0)=>{
var t88=SdfKeep(t0,SdfScope((SdfFrame t1)=>{
var t87=SdfKeep(t1,SdfScope((SdfFrame t2)=>{
var t84=SdfKeep(t2,SdfScope((SdfFrame t3)=>{
var t45=SdfKeep(t3,SdfScope((SdfFrame t4)=>{
var t35=SdfKeep(t4,SdfScope((SdfFrame t5)=>{
var t32=SdfKeep(t5,SdfScope((SdfFrame t6)=>{
var t7=SdfN(123UL,8,false);
var t8=SdfBytes(new SdfValue[]{t7});
var t9=SdfN(34UL,8,false);
var t10=SdfN(109UL,8,false);
var t11=SdfN(101UL,8,false);
var t12=SdfN(115UL,8,false);
var t13=SdfN(115UL,8,false);
var t14=SdfN(97UL,8,false);
var t15=SdfN(103UL,8,false);
var t16=SdfN(101UL,8,false);
var t17=SdfN(34UL,8,false);
var t18=SdfN(58UL,8,false);
var t19=SdfBytes(new SdfValue[]{t9,t10,t11,t12,t13,t14,t15,t16,t17,t18});
var t20=SdfConcatBytes(t8,t19);
var t31=SdfKeep(t6,SdfScope((SdfFrame t21)=>{
var t22=v221;
var t23=SdfGet(t22,0);
var t24=v222;
var t25=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t23,t24);
if(SdfTag(t25)=="ok"){return SdfScope((SdfFrame t26)=>{
var v223=SdfKeep(t26,SdfMove(SdfGet(t25,0)));
var t27=v223;
return t27;
});}
if(SdfTag(t25)=="err"){return SdfScope((SdfFrame t28)=>{
var v224=SdfKeep(t28,SdfMove(SdfGet(t25,0)));
var t29=v224;
var t30=SdfPackFresh("err", new SdfValue[]{t29});
SdfExit("return",0,t30);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t20,t31);
}));
var t33=SdfN(44UL,8,false);
var t34=SdfBytes(new SdfValue[]{t33});
return SdfConcatBytes(t32,t34);
}));
var t36=SdfN(34UL,8,false);
var t37=SdfN(101UL,8,false);
var t38=SdfN(100UL,8,false);
var t39=SdfN(105UL,8,false);
var t40=SdfN(116UL,8,false);
var t41=SdfN(115UL,8,false);
var t42=SdfN(34UL,8,false);
var t43=SdfN(58UL,8,false);
var t44=SdfBytes(new SdfValue[]{t36,t37,t38,t39,t40,t41,t42,t43});
return SdfConcatBytes(t35,t44);
}));
var t83=SdfKeep(t3,SdfScope((SdfFrame t46)=>{
return SdfScope((SdfFrame t47)=>{
var t48=SdfN(91UL,8,false);
var t49=SdfBytes(new SdfValue[]{t48});
var v225=SdfKeep(t47,SdfMove(t49));
var t50=SdfBool(true);
var v228=SdfKeep(t47,SdfMove(t50));
var t51=v221;
var t52=SdfGet(t51,1);
SdfEach(t52,227,(SdfValue t53)=>{
return SdfScope((SdfFrame t54)=>{
var v226=SdfKeep(t54,SdfMove(t53));
var t77=SdfKeep(t54,SdfScope((SdfFrame t55)=>{
var t66=SdfKeep(t55,SdfScope((SdfFrame t56)=>{
var t57=v225;
var t65=SdfKeep(t56,SdfScope((SdfFrame t58)=>{
var t59=v228;
if(SdfTest(t59)){return SdfScope((SdfFrame t60)=>{
var t61=SdfBytes(new SdfValue[]{});
return t61;
});}
return SdfScope((SdfFrame t62)=>{
var t63=SdfN(44UL,8,false);
var t64=SdfBytes(new SdfValue[]{t63});
return t64;
});
}));
return SdfConcatBytes(t57,t65);
}));
var t76=SdfKeep(t55,SdfScope((SdfFrame t67)=>{
var t68=v226;
var t69=v222;
var t70=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154(t68,t69);
if(SdfTag(t70)=="ok"){return SdfScope((SdfFrame t71)=>{
var v229=SdfKeep(t71,SdfMove(SdfGet(t70,0)));
var t72=v229;
return t72;
});}
if(SdfTag(t70)=="err"){return SdfScope((SdfFrame t73)=>{
var v230=SdfKeep(t73,SdfMove(SdfGet(t70,0)));
var t74=v230;
var t75=SdfPackFresh("err", new SdfValue[]{t74});
SdfExit("return",0,t75);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t66,t76);
}));
v225=t77;
var t78=SdfBool(false);
v228=t78;
return SdfUnit();
});
});
var t79=v225;
var t80=SdfN(93UL,8,false);
var t81=SdfBytes(new SdfValue[]{t80});
var t82=SdfConcatBytes(t79,t81);
return t82;
});
}));
return SdfConcatBytes(t45,t83);
}));
var t85=SdfN(125UL,8,false);
var t86=SdfBytes(new SdfValue[]{t85});
return SdfConcatBytes(t84,t86);
}));
return SdfPackFresh("ok", new SdfValue[]{t87});
}));
return t88;
}));
});
});}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172(SdfValue v232,SdfValue v233){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v232=SdfKeep(entry,v232);
v233=SdfKeep(entry,v233);
return SdfKeep(entry,SdfScope((SdfFrame t0)=>{
var t305=SdfKeep(t0,SdfScope((SdfFrame t1)=>{
var t304=SdfKeep(t1,SdfScope((SdfFrame t2)=>{
var t301=SdfKeep(t2,SdfScope((SdfFrame t3)=>{
var t262=SdfKeep(t3,SdfScope((SdfFrame t4)=>{
var t252=SdfKeep(t4,SdfScope((SdfFrame t5)=>{
var t249=SdfKeep(t5,SdfScope((SdfFrame t6)=>{
var t210=SdfKeep(t6,SdfScope((SdfFrame t7)=>{
var t200=SdfKeep(t7,SdfScope((SdfFrame t8)=>{
var t197=SdfKeep(t8,SdfScope((SdfFrame t9)=>{
var t158=SdfKeep(t9,SdfScope((SdfFrame t10)=>{
var t147=SdfKeep(t10,SdfScope((SdfFrame t11)=>{
var t144=SdfKeep(t11,SdfScope((SdfFrame t12)=>{
var t122=SdfKeep(t12,SdfScope((SdfFrame t13)=>{
var t110=SdfKeep(t13,SdfScope((SdfFrame t14)=>{
var t107=SdfKeep(t14,SdfScope((SdfFrame t15)=>{
var t95=SdfKeep(t15,SdfScope((SdfFrame t16)=>{
var t83=SdfKeep(t16,SdfScope((SdfFrame t17)=>{
var t80=SdfKeep(t17,SdfScope((SdfFrame t18)=>{
var t59=SdfKeep(t18,SdfScope((SdfFrame t19)=>{
var t50=SdfKeep(t19,SdfScope((SdfFrame t20)=>{
var t47=SdfKeep(t20,SdfScope((SdfFrame t21)=>{
var t22=SdfN(123UL,8,false);
var t23=SdfBytes(new SdfValue[]{t22});
var t24=SdfN(34UL,8,false);
var t25=SdfN(115UL,8,false);
var t26=SdfN(101UL,8,false);
var t27=SdfN(118UL,8,false);
var t28=SdfN(101UL,8,false);
var t29=SdfN(114UL,8,false);
var t30=SdfN(105UL,8,false);
var t31=SdfN(116UL,8,false);
var t32=SdfN(121UL,8,false);
var t33=SdfN(34UL,8,false);
var t34=SdfN(58UL,8,false);
var t35=SdfBytes(new SdfValue[]{t24,t25,t26,t27,t28,t29,t30,t31,t32,t33,t34});
var t36=SdfConcatBytes(t23,t35);
var t46=SdfKeep(t21,SdfScope((SdfFrame t37)=>{
var t38=v232;
var t39=SdfGet(t38,0);
var t40=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t39);
if(SdfTag(t40)=="ok"){return SdfScope((SdfFrame t41)=>{
var v234=SdfKeep(t41,SdfMove(SdfGet(t40,0)));
var t42=v234;
return t42;
});}
if(SdfTag(t40)=="err"){return SdfScope((SdfFrame t43)=>{
var v235=SdfKeep(t43,SdfMove(SdfGet(t40,0)));
var t44=v235;
var t45=SdfPackFresh("err", new SdfValue[]{t44});
SdfExit("return",0,t45);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t36,t46);
}));
var t48=SdfN(44UL,8,false);
var t49=SdfBytes(new SdfValue[]{t48});
return SdfConcatBytes(t47,t49);
}));
var t51=SdfN(34UL,8,false);
var t52=SdfN(99UL,8,false);
var t53=SdfN(111UL,8,false);
var t54=SdfN(100UL,8,false);
var t55=SdfN(101UL,8,false);
var t56=SdfN(34UL,8,false);
var t57=SdfN(58UL,8,false);
var t58=SdfBytes(new SdfValue[]{t51,t52,t53,t54,t55,t56,t57});
return SdfConcatBytes(t50,t58);
}));
var t79=SdfKeep(t18,SdfScope((SdfFrame t60)=>{
var t61=v232;
var t62=SdfGet(t61,1);
if(SdfTag(t62)=="some"){return SdfScope((SdfFrame t63)=>{
var v236=SdfKeep(t63,SdfMove(SdfGet(t62,0)));
var t72=SdfKeep(t63,SdfScope((SdfFrame t64)=>{
var t65=v236;
var t66=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t65);
if(SdfTag(t66)=="ok"){return SdfScope((SdfFrame t67)=>{
var v237=SdfKeep(t67,SdfMove(SdfGet(t66,0)));
var t68=v237;
return t68;
});}
if(SdfTag(t66)=="err"){return SdfScope((SdfFrame t69)=>{
var v238=SdfKeep(t69,SdfMove(SdfGet(t66,0)));
var t70=v238;
var t71=SdfPackFresh("err", new SdfValue[]{t70});
SdfExit("return",0,t71);
return SdfUnit();
});}
return SdfFail();
}));
return t72;
});}
if(SdfTag(t62)=="none"){return SdfScope((SdfFrame t73)=>{
var t74=SdfN(110UL,8,false);
var t75=SdfN(117UL,8,false);
var t76=SdfN(108UL,8,false);
var t77=SdfN(108UL,8,false);
var t78=SdfBytes(new SdfValue[]{t74,t75,t76,t77});
return t78;
});}
return SdfFail();
}));
return SdfConcatBytes(t59,t79);
}));
var t81=SdfN(44UL,8,false);
var t82=SdfBytes(new SdfValue[]{t81});
return SdfConcatBytes(t80,t82);
}));
var t84=SdfN(34UL,8,false);
var t85=SdfN(109UL,8,false);
var t86=SdfN(101UL,8,false);
var t87=SdfN(115UL,8,false);
var t88=SdfN(115UL,8,false);
var t89=SdfN(97UL,8,false);
var t90=SdfN(103UL,8,false);
var t91=SdfN(101UL,8,false);
var t92=SdfN(34UL,8,false);
var t93=SdfN(58UL,8,false);
var t94=SdfBytes(new SdfValue[]{t84,t85,t86,t87,t88,t89,t90,t91,t92,t93});
return SdfConcatBytes(t83,t94);
}));
var t106=SdfKeep(t15,SdfScope((SdfFrame t96)=>{
var t97=v232;
var t98=SdfGet(t97,2);
var t99=v233;
var t100=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t98,t99);
if(SdfTag(t100)=="ok"){return SdfScope((SdfFrame t101)=>{
var v239=SdfKeep(t101,SdfMove(SdfGet(t100,0)));
var t102=v239;
return t102;
});}
if(SdfTag(t100)=="err"){return SdfScope((SdfFrame t103)=>{
var v240=SdfKeep(t103,SdfMove(SdfGet(t100,0)));
var t104=v240;
var t105=SdfPackFresh("err", new SdfValue[]{t104});
SdfExit("return",0,t105);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t95,t106);
}));
var t108=SdfN(44UL,8,false);
var t109=SdfBytes(new SdfValue[]{t108});
return SdfConcatBytes(t107,t109);
}));
var t111=SdfN(34UL,8,false);
var t112=SdfN(112UL,8,false);
var t113=SdfN(114UL,8,false);
var t114=SdfN(105UL,8,false);
var t115=SdfN(109UL,8,false);
var t116=SdfN(97UL,8,false);
var t117=SdfN(114UL,8,false);
var t118=SdfN(121UL,8,false);
var t119=SdfN(34UL,8,false);
var t120=SdfN(58UL,8,false);
var t121=SdfBytes(new SdfValue[]{t111,t112,t113,t114,t115,t116,t117,t118,t119,t120});
return SdfConcatBytes(t110,t121);
}));
var t143=SdfKeep(t12,SdfScope((SdfFrame t123)=>{
var t124=v232;
var t125=SdfGet(t124,3);
if(SdfTag(t125)=="some"){return SdfScope((SdfFrame t126)=>{
var v241=SdfKeep(t126,SdfMove(SdfGet(t125,0)));
var t136=SdfKeep(t126,SdfScope((SdfFrame t127)=>{
var t128=v241;
var t129=v233;
var t130=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(t128,t129);
if(SdfTag(t130)=="ok"){return SdfScope((SdfFrame t131)=>{
var v242=SdfKeep(t131,SdfMove(SdfGet(t130,0)));
var t132=v242;
return t132;
});}
if(SdfTag(t130)=="err"){return SdfScope((SdfFrame t133)=>{
var v243=SdfKeep(t133,SdfMove(SdfGet(t130,0)));
var t134=v243;
var t135=SdfPackFresh("err", new SdfValue[]{t134});
SdfExit("return",0,t135);
return SdfUnit();
});}
return SdfFail();
}));
return t136;
});}
if(SdfTag(t125)=="none"){return SdfScope((SdfFrame t137)=>{
var t138=SdfN(110UL,8,false);
var t139=SdfN(117UL,8,false);
var t140=SdfN(108UL,8,false);
var t141=SdfN(108UL,8,false);
var t142=SdfBytes(new SdfValue[]{t138,t139,t140,t141});
return t142;
});}
return SdfFail();
}));
return SdfConcatBytes(t122,t143);
}));
var t145=SdfN(44UL,8,false);
var t146=SdfBytes(new SdfValue[]{t145});
return SdfConcatBytes(t144,t146);
}));
var t148=SdfN(34UL,8,false);
var t149=SdfN(108UL,8,false);
var t150=SdfN(97UL,8,false);
var t151=SdfN(98UL,8,false);
var t152=SdfN(101UL,8,false);
var t153=SdfN(108UL,8,false);
var t154=SdfN(115UL,8,false);
var t155=SdfN(34UL,8,false);
var t156=SdfN(58UL,8,false);
var t157=SdfBytes(new SdfValue[]{t148,t149,t150,t151,t152,t153,t154,t155,t156});
return SdfConcatBytes(t147,t157);
}));
var t196=SdfKeep(t9,SdfScope((SdfFrame t159)=>{
return SdfScope((SdfFrame t160)=>{
var t161=SdfN(91UL,8,false);
var t162=SdfBytes(new SdfValue[]{t161});
var v244=SdfKeep(t160,SdfMove(t162));
var t163=SdfBool(true);
var v247=SdfKeep(t160,SdfMove(t163));
var t164=v232;
var t165=SdfGet(t164,4);
SdfEach(t165,246,(SdfValue t166)=>{
return SdfScope((SdfFrame t167)=>{
var v245=SdfKeep(t167,SdfMove(t166));
var t190=SdfKeep(t167,SdfScope((SdfFrame t168)=>{
var t179=SdfKeep(t168,SdfScope((SdfFrame t169)=>{
var t170=v244;
var t178=SdfKeep(t169,SdfScope((SdfFrame t171)=>{
var t172=v247;
if(SdfTest(t172)){return SdfScope((SdfFrame t173)=>{
var t174=SdfBytes(new SdfValue[]{});
return t174;
});}
return SdfScope((SdfFrame t175)=>{
var t176=SdfN(44UL,8,false);
var t177=SdfBytes(new SdfValue[]{t176});
return t177;
});
}));
return SdfConcatBytes(t170,t178);
}));
var t189=SdfKeep(t168,SdfScope((SdfFrame t180)=>{
var t181=v245;
var t182=v233;
var t183=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146(t181,t182);
if(SdfTag(t183)=="ok"){return SdfScope((SdfFrame t184)=>{
var v248=SdfKeep(t184,SdfMove(SdfGet(t183,0)));
var t185=v248;
return t185;
});}
if(SdfTag(t183)=="err"){return SdfScope((SdfFrame t186)=>{
var v249=SdfKeep(t186,SdfMove(SdfGet(t183,0)));
var t187=v249;
var t188=SdfPackFresh("err", new SdfValue[]{t187});
SdfExit("return",0,t188);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t179,t189);
}));
v244=t190;
var t191=SdfBool(false);
v247=t191;
return SdfUnit();
});
});
var t192=v244;
var t193=SdfN(93UL,8,false);
var t194=SdfBytes(new SdfValue[]{t193});
var t195=SdfConcatBytes(t192,t194);
return t195;
});
}));
return SdfConcatBytes(t158,t196);
}));
var t198=SdfN(44UL,8,false);
var t199=SdfBytes(new SdfValue[]{t198});
return SdfConcatBytes(t197,t199);
}));
var t201=SdfN(34UL,8,false);
var t202=SdfN(110UL,8,false);
var t203=SdfN(111UL,8,false);
var t204=SdfN(116UL,8,false);
var t205=SdfN(101UL,8,false);
var t206=SdfN(115UL,8,false);
var t207=SdfN(34UL,8,false);
var t208=SdfN(58UL,8,false);
var t209=SdfBytes(new SdfValue[]{t201,t202,t203,t204,t205,t206,t207,t208});
return SdfConcatBytes(t200,t209);
}));
var t248=SdfKeep(t6,SdfScope((SdfFrame t211)=>{
return SdfScope((SdfFrame t212)=>{
var t213=SdfN(91UL,8,false);
var t214=SdfBytes(new SdfValue[]{t213});
var v250=SdfKeep(t212,SdfMove(t214));
var t215=SdfBool(true);
var v253=SdfKeep(t212,SdfMove(t215));
var t216=v232;
var t217=SdfGet(t216,5);
SdfEach(t217,252,(SdfValue t218)=>{
return SdfScope((SdfFrame t219)=>{
var v251=SdfKeep(t219,SdfMove(t218));
var t242=SdfKeep(t219,SdfScope((SdfFrame t220)=>{
var t231=SdfKeep(t220,SdfScope((SdfFrame t221)=>{
var t222=v250;
var t230=SdfKeep(t221,SdfScope((SdfFrame t223)=>{
var t224=v253;
if(SdfTest(t224)){return SdfScope((SdfFrame t225)=>{
var t226=SdfBytes(new SdfValue[]{});
return t226;
});}
return SdfScope((SdfFrame t227)=>{
var t228=SdfN(44UL,8,false);
var t229=SdfBytes(new SdfValue[]{t228});
return t229;
});
}));
return SdfConcatBytes(t222,t230);
}));
var t241=SdfKeep(t220,SdfScope((SdfFrame t232)=>{
var t233=v251;
var t234=v233;
var t235=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t233,t234);
if(SdfTag(t235)=="ok"){return SdfScope((SdfFrame t236)=>{
var v254=SdfKeep(t236,SdfMove(SdfGet(t235,0)));
var t237=v254;
return t237;
});}
if(SdfTag(t235)=="err"){return SdfScope((SdfFrame t238)=>{
var v255=SdfKeep(t238,SdfMove(SdfGet(t235,0)));
var t239=v255;
var t240=SdfPackFresh("err", new SdfValue[]{t239});
SdfExit("return",0,t240);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t231,t241);
}));
v250=t242;
var t243=SdfBool(false);
v253=t243;
return SdfUnit();
});
});
var t244=v250;
var t245=SdfN(93UL,8,false);
var t246=SdfBytes(new SdfValue[]{t245});
var t247=SdfConcatBytes(t244,t246);
return t247;
});
}));
return SdfConcatBytes(t210,t248);
}));
var t250=SdfN(44UL,8,false);
var t251=SdfBytes(new SdfValue[]{t250});
return SdfConcatBytes(t249,t251);
}));
var t253=SdfN(34UL,8,false);
var t254=SdfN(102UL,8,false);
var t255=SdfN(105UL,8,false);
var t256=SdfN(120UL,8,false);
var t257=SdfN(101UL,8,false);
var t258=SdfN(115UL,8,false);
var t259=SdfN(34UL,8,false);
var t260=SdfN(58UL,8,false);
var t261=SdfBytes(new SdfValue[]{t253,t254,t255,t256,t257,t258,t259,t260});
return SdfConcatBytes(t252,t261);
}));
var t300=SdfKeep(t3,SdfScope((SdfFrame t263)=>{
return SdfScope((SdfFrame t264)=>{
var t265=SdfN(91UL,8,false);
var t266=SdfBytes(new SdfValue[]{t265});
var v256=SdfKeep(t264,SdfMove(t266));
var t267=SdfBool(true);
var v259=SdfKeep(t264,SdfMove(t267));
var t268=v232;
var t269=SdfGet(t268,6);
SdfEach(t269,258,(SdfValue t270)=>{
return SdfScope((SdfFrame t271)=>{
var v257=SdfKeep(t271,SdfMove(t270));
var t294=SdfKeep(t271,SdfScope((SdfFrame t272)=>{
var t283=SdfKeep(t272,SdfScope((SdfFrame t273)=>{
var t274=v256;
var t282=SdfKeep(t273,SdfScope((SdfFrame t275)=>{
var t276=v259;
if(SdfTest(t276)){return SdfScope((SdfFrame t277)=>{
var t278=SdfBytes(new SdfValue[]{});
return t278;
});}
return SdfScope((SdfFrame t279)=>{
var t280=SdfN(44UL,8,false);
var t281=SdfBytes(new SdfValue[]{t280});
return t281;
});
}));
return SdfConcatBytes(t274,t282);
}));
var t293=SdfKeep(t272,SdfScope((SdfFrame t284)=>{
var t285=v257;
var t286=v233;
var t287=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161(t285,t286);
if(SdfTag(t287)=="ok"){return SdfScope((SdfFrame t288)=>{
var v260=SdfKeep(t288,SdfMove(SdfGet(t287,0)));
var t289=v260;
return t289;
});}
if(SdfTag(t287)=="err"){return SdfScope((SdfFrame t290)=>{
var v261=SdfKeep(t290,SdfMove(SdfGet(t287,0)));
var t291=v261;
var t292=SdfPackFresh("err", new SdfValue[]{t291});
SdfExit("return",0,t292);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t283,t293);
}));
v256=t294;
var t295=SdfBool(false);
v259=t295;
return SdfUnit();
});
});
var t296=v256;
var t297=SdfN(93UL,8,false);
var t298=SdfBytes(new SdfValue[]{t297});
var t299=SdfConcatBytes(t296,t298);
return t299;
});
}));
return SdfConcatBytes(t262,t300);
}));
var t302=SdfN(125UL,8,false);
var t303=SdfBytes(new SdfValue[]{t302});
return SdfConcatBytes(t301,t303);
}));
return SdfPackFresh("ok", new SdfValue[]{t304});
}));
return t305;
}));
});
});}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203(SdfValue v263,SdfValue v264){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v263=SdfKeep(entry,v263);
v264=SdfKeep(entry,v264);
return SdfKeep(entry,SdfScope((SdfFrame t0)=>{
var t64=SdfKeep(t0,SdfScope((SdfFrame t1)=>{
var t63=SdfKeep(t1,SdfScope((SdfFrame t2)=>{
var t60=SdfKeep(t2,SdfScope((SdfFrame t3)=>{
var t4=SdfN(123UL,8,false);
var t5=SdfBytes(new SdfValue[]{t4});
var t6=SdfN(34UL,8,false);
var t7=SdfN(100UL,8,false);
var t8=SdfN(105UL,8,false);
var t9=SdfN(97UL,8,false);
var t10=SdfN(103UL,8,false);
var t11=SdfN(110UL,8,false);
var t12=SdfN(111UL,8,false);
var t13=SdfN(115UL,8,false);
var t14=SdfN(116UL,8,false);
var t15=SdfN(105UL,8,false);
var t16=SdfN(99UL,8,false);
var t17=SdfN(115UL,8,false);
var t18=SdfN(34UL,8,false);
var t19=SdfN(58UL,8,false);
var t20=SdfBytes(new SdfValue[]{t6,t7,t8,t9,t10,t11,t12,t13,t14,t15,t16,t17,t18,t19});
var t21=SdfConcatBytes(t5,t20);
var t59=SdfKeep(t3,SdfScope((SdfFrame t22)=>{
return SdfScope((SdfFrame t23)=>{
var t24=SdfN(91UL,8,false);
var t25=SdfBytes(new SdfValue[]{t24});
var v265=SdfKeep(t23,SdfMove(t25));
var t26=SdfBool(true);
var v268=SdfKeep(t23,SdfMove(t26));
var t27=v263;
var t28=SdfGet(t27,0);
SdfEach(t28,267,(SdfValue t29)=>{
return SdfScope((SdfFrame t30)=>{
var v266=SdfKeep(t30,SdfMove(t29));
var t53=SdfKeep(t30,SdfScope((SdfFrame t31)=>{
var t42=SdfKeep(t31,SdfScope((SdfFrame t32)=>{
var t33=v265;
var t41=SdfKeep(t32,SdfScope((SdfFrame t34)=>{
var t35=v268;
if(SdfTest(t35)){return SdfScope((SdfFrame t36)=>{
var t37=SdfBytes(new SdfValue[]{});
return t37;
});}
return SdfScope((SdfFrame t38)=>{
var t39=SdfN(44UL,8,false);
var t40=SdfBytes(new SdfValue[]{t39});
return t40;
});
}));
return SdfConcatBytes(t33,t41);
}));
var t52=SdfKeep(t31,SdfScope((SdfFrame t43)=>{
var t44=v266;
var t45=v264;
var t46=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172(t44,t45);
if(SdfTag(t46)=="ok"){return SdfScope((SdfFrame t47)=>{
var v269=SdfKeep(t47,SdfMove(SdfGet(t46,0)));
var t48=v269;
return t48;
});}
if(SdfTag(t46)=="err"){return SdfScope((SdfFrame t49)=>{
var v270=SdfKeep(t49,SdfMove(SdfGet(t46,0)));
var t50=v270;
var t51=SdfPackFresh("err", new SdfValue[]{t50});
SdfExit("return",0,t51);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t42,t52);
}));
v265=t53;
var t54=SdfBool(false);
v268=t54;
return SdfUnit();
});
});
var t55=v265;
var t56=SdfN(93UL,8,false);
var t57=SdfBytes(new SdfValue[]{t56});
var t58=SdfConcatBytes(t55,t57);
return t58;
});
}));
return SdfConcatBytes(t21,t59);
}));
var t61=SdfN(125UL,8,false);
var t62=SdfBytes(new SdfValue[]{t61});
return SdfConcatBytes(t60,t62);
}));
return SdfPackFresh("ok", new SdfValue[]{t63});
}));
return t64;
}));
});
});}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212(SdfValue v272,SdfValue v273){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212NativeParameters(v272,SdfSequence1Unbox(v273));}
internal static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212NativeParameters(SdfValue v272,SdfRecord1[] s273){// checked non-owning native completion
var t0=v272;
var t1=s273;
var t2=SdfSequence1Box(t1);
var t3=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203(t0,t2);
SdfValue t4;
if(SdfTag(t3)=="ok"){
var v274=SdfGet(t3,0);
var t5=v274;
t4=t5;
}
else if(SdfTag(t3)=="err"){
var v275=SdfGet(t3,0);
var t6=v275;
var t7=SdfPackFresh("err", new SdfValue[]{t6});
return t7;
}
else{throw new SdfTrap();}
var t8=SdfPackFresh("ok", new SdfValue[]{t4});
return t8;
}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(SdfValue v277,SdfValue v278){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217NativeParameters(v277,SdfSequence1Unbox(v278));}
internal static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217NativeParameters(SdfValue v277,SdfRecord1[] s278){return SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217NativeBytes(v277,s278).Box();}
internal static SdfNativeBytesResult SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217NativeBytes(SdfValue v277,SdfRecord1[] s278){// checked non-owning native completion
var t0=v277;
var t1=s278;
var t2=SdfSequence1Box(t1);
var t3=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(t0,t2);
SdfValue t4;
if(SdfTag(t3)=="ok"){
var v280=SdfGet(t3,0);
var t5=v280;
t4=t5;
}
else if(SdfTag(t3)=="err"){
var v281=SdfGet(t3,0);
var t6=v281;
return new SdfNativeBytesResult(false,null,t6);
}
else{throw new SdfTrap();}
var v279=SdfKeep(null,SdfMove(t4));
var t7=new byte[]{(byte)32UL,(byte)32UL,(byte)45UL,(byte)45UL,(byte)62UL,(byte)32UL};
var t8=v279;
var t9=SdfGet(t8,0);
var t10=SdfGet(t9,0);
var t11=SdfN((ulong)18446744073709551615UL,64,false);
var t12=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t10,t11);
SdfValue t13;
if(SdfTag(t12)=="ok"){
var v282=SdfGet(t12,0);
var t14=v282;
t13=t14;
}
else if(SdfTag(t12)=="err"){
var v283=SdfGet(t12,0);
var t15=SdfText("invalid-text");
return new SdfNativeBytesResult(false,null,t15);
}
else{throw new SdfTrap();}
var t16=SdfConcatArray(t7,t13);
var t17=v279;
var t18=SdfGet(t17,0);
var t19=SdfGet(t18,3);
SdfValue t20;
if(SdfTag(t19)=="some"){
var v288=SdfGet(t19,0);
var t21=new byte[]{(byte)58UL};
var t22=v288;
var t23=SdfGet(t22,0);
var t24=SdfGet(t23,1);
var t25=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t24);
SdfValue t26;
if(SdfTag(t25)=="ok"){
var v289=SdfGet(t25,0);
var t27=v289;
t26=t27;
}
else if(SdfTag(t25)=="err"){
var v290=SdfGet(t25,0);
var t28=v290;
return new SdfNativeBytesResult(false,null,t28);
}
else{throw new SdfTrap();}
var t29=SdfConcatArray(t21,t26);
var t30=new byte[]{(byte)58UL};
var t31=SdfConcatArray(t29,t30);
var t32=v288;
var t33=SdfGet(t32,0);
var t34=SdfGet(t33,2);
var t35=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t34);
SdfValue t36;
if(SdfTag(t35)=="ok"){
var v291=SdfGet(t35,0);
var t37=v291;
t36=t37;
}
else if(SdfTag(t35)=="err"){
var v292=SdfGet(t35,0);
var t38=v292;
return new SdfNativeBytesResult(false,null,t38);
}
else{throw new SdfTrap();}
var t39=SdfConcatArray(t31,t36);
var t40=SdfBytesFresh(t39);
t20=t40;
}
else if(SdfTag(t19)=="none"){
var t41=new byte[]{(byte)58UL,(byte)98UL,(byte)121UL,(byte)116UL,(byte)101UL,(byte)115UL,(byte)32UL};
var t42=v279;
var t43=SdfGet(t42,0);
var t44=SdfGet(t43,1);
var t45=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t44);
SdfValue t46;
if(SdfTag(t45)=="ok"){
var v284=SdfGet(t45,0);
var t47=v284;
t46=t47;
}
else if(SdfTag(t45)=="err"){
var v285=SdfGet(t45,0);
var t48=v285;
return new SdfNativeBytesResult(false,null,t48);
}
else{throw new SdfTrap();}
var t49=SdfConcatArray(t41,t46);
var t50=new byte[]{(byte)46UL,(byte)46UL};
var t51=SdfConcatArray(t49,t50);
var t52=v279;
var t53=SdfGet(t52,0);
var t54=SdfGet(t53,2);
var t55=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t54);
SdfValue t56;
if(SdfTag(t55)=="ok"){
var v286=SdfGet(t55,0);
var t57=v286;
t56=t57;
}
else if(SdfTag(t55)=="err"){
var v287=SdfGet(t55,0);
var t58=v287;
return new SdfNativeBytesResult(false,null,t58);
}
else{throw new SdfTrap();}
var t59=SdfConcatArray(t51,t56);
var t60=SdfBytesFresh(t59);
t20=t60;
}
else{throw new SdfTrap();}
var t61=SdfConcatArray(t16,t20);
var t62=v279;
var t63=SdfGet(t62,1);
SdfValue t64;
if(SdfTag(t63)=="some"){
var v293=SdfGet(t63,0);
var t65=new byte[]{(byte)10UL,(byte)32UL,(byte)32UL,(byte)124UL,(byte)32UL};
var t66=v293;
var t67=SdfGet(t66,4);
var t68=SdfConcatArray(t65,t67);
var t69=SdfBytesFresh(t68);
t64=t69;
}
else if(SdfTag(t63)=="none"){
var t70=new byte[]{};
var t71=SdfBytesFresh(t70);
t64=t71;
}
else{throw new SdfTrap();}
var t72=SdfConcatArray(t61,t64);
return new SdfNativeBytesResult(true,t72,null);
}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235(SdfValue v295,SdfValue v296){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v295=SdfKeep(entry,v295);
v296=SdfKeep(entry,v296);
return SdfKeep(entry,SdfScope((SdfFrame t0)=>{
var t332=SdfKeep(t0,SdfScope((SdfFrame t1)=>{
var t331=SdfKeep(t1,SdfScope((SdfFrame t2)=>{
var t204=SdfKeep(t2,SdfScope((SdfFrame t3)=>{
var t153=SdfKeep(t3,SdfScope((SdfFrame t4)=>{
var t84=SdfKeep(t4,SdfScope((SdfFrame t5)=>{
var t62=SdfKeep(t5,SdfScope((SdfFrame t6)=>{
var t49=SdfKeep(t6,SdfScope((SdfFrame t7)=>{
var t45=SdfKeep(t7,SdfScope((SdfFrame t8)=>{
var t19=SdfKeep(t8,SdfScope((SdfFrame t9)=>{
var t10=v295;
var t11=SdfGet(t10,0);
var t12=SdfN(18446744073709551615UL,64,false);
var t13=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t11,t12);
if(SdfTag(t13)=="ok"){return SdfScope((SdfFrame t14)=>{
var v297=SdfKeep(t14,SdfMove(SdfGet(t13,0)));
var t15=v297;
return t15;
});}
if(SdfTag(t13)=="err"){return SdfScope((SdfFrame t16)=>{
var v298=SdfKeep(t16,SdfMove(SdfGet(t13,0)));
var t17=SdfText("invalid-text");
var t18=SdfPackFresh("err", new SdfValue[]{t17});
SdfExit("return",0,t18);
return SdfUnit();
});}
return SdfFail();
}));
var t44=SdfKeep(t8,SdfScope((SdfFrame t20)=>{
var t21=v295;
var t22=SdfGet(t21,1);
if(SdfTag(t22)=="some"){return SdfScope((SdfFrame t23)=>{
var v299=SdfKeep(t23,SdfMove(SdfGet(t22,0)));
var t41=SdfKeep(t23,SdfScope((SdfFrame t24)=>{
var t38=SdfKeep(t24,SdfScope((SdfFrame t25)=>{
var t26=SdfN(91UL,8,false);
var t27=SdfBytes(new SdfValue[]{t26});
var t37=SdfKeep(t25,SdfScope((SdfFrame t28)=>{
var t29=v299;
var t30=SdfN(18446744073709551615UL,64,false);
var t31=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t29,t30);
if(SdfTag(t31)=="ok"){return SdfScope((SdfFrame t32)=>{
var v300=SdfKeep(t32,SdfMove(SdfGet(t31,0)));
var t33=v300;
return t33;
});}
if(SdfTag(t31)=="err"){return SdfScope((SdfFrame t34)=>{
var v301=SdfKeep(t34,SdfMove(SdfGet(t31,0)));
var t35=SdfText("invalid-text");
var t36=SdfPackFresh("err", new SdfValue[]{t35});
SdfExit("return",0,t36);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t27,t37);
}));
var t39=SdfN(93UL,8,false);
var t40=SdfBytes(new SdfValue[]{t39});
return SdfConcatBytes(t38,t40);
}));
return t41;
});}
if(SdfTag(t22)=="none"){return SdfScope((SdfFrame t42)=>{
var t43=SdfBytes(new SdfValue[]{});
return t43;
});}
return SdfFail();
}));
return SdfConcatBytes(t19,t44);
}));
var t46=SdfN(58UL,8,false);
var t47=SdfN(32UL,8,false);
var t48=SdfBytes(new SdfValue[]{t46,t47});
return SdfConcatBytes(t45,t48);
}));
var t61=SdfKeep(t6,SdfScope((SdfFrame t50)=>{
var t51=v295;
var t52=SdfGet(t51,2);
var t53=SdfGet(t52,0);
var t54=SdfN(18446744073709551615UL,64,false);
var t55=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t53,t54);
if(SdfTag(t55)=="ok"){return SdfScope((SdfFrame t56)=>{
var v302=SdfKeep(t56,SdfMove(SdfGet(t55,0)));
var t57=v302;
return t57;
});}
if(SdfTag(t55)=="err"){return SdfScope((SdfFrame t58)=>{
var v303=SdfKeep(t58,SdfMove(SdfGet(t55,0)));
var t59=SdfText("invalid-text");
var t60=SdfPackFresh("err", new SdfValue[]{t59});
SdfExit("return",0,t60);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t49,t61);
}));
var t83=SdfKeep(t5,SdfScope((SdfFrame t63)=>{
var t64=v295;
var t65=SdfGet(t64,3);
if(SdfTag(t65)=="some"){return SdfScope((SdfFrame t66)=>{
var v304=SdfKeep(t66,SdfMove(SdfGet(t65,0)));
var t80=SdfKeep(t66,SdfScope((SdfFrame t67)=>{
var t68=SdfN(10UL,8,false);
var t69=SdfBytes(new SdfValue[]{t68});
var t79=SdfKeep(t67,SdfScope((SdfFrame t70)=>{
var t71=v304;
var t72=v296;
var t73=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(t71,t72);
if(SdfTag(t73)=="ok"){return SdfScope((SdfFrame t74)=>{
var v305=SdfKeep(t74,SdfMove(SdfGet(t73,0)));
var t75=v305;
return t75;
});}
if(SdfTag(t73)=="err"){return SdfScope((SdfFrame t76)=>{
var v306=SdfKeep(t76,SdfMove(SdfGet(t73,0)));
var t77=v306;
var t78=SdfPackFresh("err", new SdfValue[]{t77});
SdfExit("return",0,t78);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t69,t79);
}));
return t80;
});}
if(SdfTag(t65)=="none"){return SdfScope((SdfFrame t81)=>{
var t82=SdfBytes(new SdfValue[]{});
return t82;
});}
return SdfFail();
}));
return SdfConcatBytes(t62,t83);
}));
var t152=SdfKeep(t4,SdfScope((SdfFrame t85)=>{
return SdfScope((SdfFrame t86)=>{
var t87=SdfBytes(new SdfValue[]{});
var v307=SdfKeep(t86,SdfMove(t87));
var t88=SdfBool(true);
var v310=SdfKeep(t86,SdfMove(t88));
var t89=v295;
var t90=SdfGet(t89,4);
SdfEach(t90,309,(SdfValue t91)=>{
return SdfScope((SdfFrame t92)=>{
var v308=SdfKeep(t92,SdfMove(t91));
var t147=SdfKeep(t92,SdfScope((SdfFrame t93)=>{
var t103=SdfKeep(t93,SdfScope((SdfFrame t94)=>{
var t95=v307;
var t102=SdfKeep(t94,SdfScope((SdfFrame t96)=>{
var t97=v310;
if(SdfTest(t97)){return SdfScope((SdfFrame t98)=>{
var t99=SdfBytes(new SdfValue[]{});
return t99;
});}
return SdfScope((SdfFrame t100)=>{
var t101=SdfBytes(new SdfValue[]{});
return t101;
});
}));
return SdfConcatBytes(t95,t102);
}));
var t146=SdfKeep(t93,SdfScope((SdfFrame t104)=>{
var t119=SdfKeep(t104,SdfScope((SdfFrame t105)=>{
var t106=SdfN(10UL,8,false);
var t107=SdfBytes(new SdfValue[]{t106});
var t118=SdfKeep(t105,SdfScope((SdfFrame t108)=>{
var t109=v308;
var t110=SdfGet(t109,0);
var t111=v296;
var t112=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(t110,t111);
if(SdfTag(t112)=="ok"){return SdfScope((SdfFrame t113)=>{
var v311=SdfKeep(t113,SdfMove(SdfGet(t112,0)));
var t114=v311;
return t114;
});}
if(SdfTag(t112)=="err"){return SdfScope((SdfFrame t115)=>{
var v312=SdfKeep(t115,SdfMove(SdfGet(t112,0)));
var t116=v312;
var t117=SdfPackFresh("err", new SdfValue[]{t116});
SdfExit("return",0,t117);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t107,t118);
}));
var t145=SdfKeep(t104,SdfScope((SdfFrame t120)=>{
var t121=v308;
var t122=SdfGet(t121,1);
if(SdfTag(t122)=="some"){return SdfScope((SdfFrame t123)=>{
var v313=SdfKeep(t123,SdfMove(SdfGet(t122,0)));
var t142=SdfKeep(t123,SdfScope((SdfFrame t124)=>{
var t125=SdfN(10UL,8,false);
var t126=SdfN(32UL,8,false);
var t127=SdfN(32UL,8,false);
var t128=SdfN(61UL,8,false);
var t129=SdfN(32UL,8,false);
var t130=SdfBytes(new SdfValue[]{t125,t126,t127,t128,t129});
var t141=SdfKeep(t124,SdfScope((SdfFrame t131)=>{
var t132=v313;
var t133=SdfGet(t132,0);
var t134=SdfN(18446744073709551615UL,64,false);
var t135=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t133,t134);
if(SdfTag(t135)=="ok"){return SdfScope((SdfFrame t136)=>{
var v314=SdfKeep(t136,SdfMove(SdfGet(t135,0)));
var t137=v314;
return t137;
});}
if(SdfTag(t135)=="err"){return SdfScope((SdfFrame t138)=>{
var v315=SdfKeep(t138,SdfMove(SdfGet(t135,0)));
var t139=SdfText("invalid-text");
var t140=SdfPackFresh("err", new SdfValue[]{t139});
SdfExit("return",0,t140);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t130,t141);
}));
return t142;
});}
if(SdfTag(t122)=="none"){return SdfScope((SdfFrame t143)=>{
var t144=SdfBytes(new SdfValue[]{});
return t144;
});}
return SdfFail();
}));
return SdfConcatBytes(t119,t145);
}));
return SdfConcatBytes(t103,t146);
}));
v307=t147;
var t148=SdfBool(false);
v310=t148;
return SdfUnit();
});
});
var t149=v307;
var t150=SdfBytes(new SdfValue[]{});
var t151=SdfConcatBytes(t149,t150);
return t151;
});
}));
return SdfConcatBytes(t84,t152);
}));
var t203=SdfKeep(t3,SdfScope((SdfFrame t154)=>{
return SdfScope((SdfFrame t155)=>{
var t156=SdfBytes(new SdfValue[]{});
var v316=SdfKeep(t155,SdfMove(t156));
var t157=SdfBool(true);
var v319=SdfKeep(t155,SdfMove(t157));
var t158=v295;
var t159=SdfGet(t158,5);
SdfEach(t159,318,(SdfValue t160)=>{
return SdfScope((SdfFrame t161)=>{
var v317=SdfKeep(t161,SdfMove(t160));
var t198=SdfKeep(t161,SdfScope((SdfFrame t162)=>{
var t172=SdfKeep(t162,SdfScope((SdfFrame t163)=>{
var t164=v316;
var t171=SdfKeep(t163,SdfScope((SdfFrame t165)=>{
var t166=v319;
if(SdfTest(t166)){return SdfScope((SdfFrame t167)=>{
var t168=SdfBytes(new SdfValue[]{});
return t168;
});}
return SdfScope((SdfFrame t169)=>{
var t170=SdfBytes(new SdfValue[]{});
return t170;
});
}));
return SdfConcatBytes(t164,t171);
}));
var t197=SdfKeep(t162,SdfScope((SdfFrame t173)=>{
var t174=SdfN(10UL,8,false);
var t175=SdfN(32UL,8,false);
var t176=SdfN(32UL,8,false);
var t177=SdfN(61UL,8,false);
var t178=SdfN(32UL,8,false);
var t179=SdfN(110UL,8,false);
var t180=SdfN(111UL,8,false);
var t181=SdfN(116UL,8,false);
var t182=SdfN(101UL,8,false);
var t183=SdfN(58UL,8,false);
var t184=SdfN(32UL,8,false);
var t185=SdfBytes(new SdfValue[]{t174,t175,t176,t177,t178,t179,t180,t181,t182,t183,t184});
var t196=SdfKeep(t173,SdfScope((SdfFrame t186)=>{
var t187=v317;
var t188=SdfGet(t187,0);
var t189=SdfN(18446744073709551615UL,64,false);
var t190=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t188,t189);
if(SdfTag(t190)=="ok"){return SdfScope((SdfFrame t191)=>{
var v320=SdfKeep(t191,SdfMove(SdfGet(t190,0)));
var t192=v320;
return t192;
});}
if(SdfTag(t190)=="err"){return SdfScope((SdfFrame t193)=>{
var v321=SdfKeep(t193,SdfMove(SdfGet(t190,0)));
var t194=SdfText("invalid-text");
var t195=SdfPackFresh("err", new SdfValue[]{t194});
SdfExit("return",0,t195);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t185,t196);
}));
return SdfConcatBytes(t172,t197);
}));
v316=t198;
var t199=SdfBool(false);
v319=t199;
return SdfUnit();
});
});
var t200=v316;
var t201=SdfBytes(new SdfValue[]{});
var t202=SdfConcatBytes(t200,t201);
return t202;
});
}));
return SdfConcatBytes(t153,t203);
}));
var t330=SdfKeep(t2,SdfScope((SdfFrame t205)=>{
return SdfScope((SdfFrame t206)=>{
var t207=SdfBytes(new SdfValue[]{});
var v322=SdfKeep(t206,SdfMove(t207));
var t208=SdfBool(true);
var v325=SdfKeep(t206,SdfMove(t208));
var t209=v295;
var t210=SdfGet(t209,6);
SdfEach(t210,324,(SdfValue t211)=>{
return SdfScope((SdfFrame t212)=>{
var v323=SdfKeep(t212,SdfMove(t211));
var t325=SdfKeep(t212,SdfScope((SdfFrame t213)=>{
var t223=SdfKeep(t213,SdfScope((SdfFrame t214)=>{
var t215=v322;
var t222=SdfKeep(t214,SdfScope((SdfFrame t216)=>{
var t217=v325;
if(SdfTest(t217)){return SdfScope((SdfFrame t218)=>{
var t219=SdfBytes(new SdfValue[]{});
return t219;
});}
return SdfScope((SdfFrame t220)=>{
var t221=SdfBytes(new SdfValue[]{});
return t221;
});
}));
return SdfConcatBytes(t215,t222);
}));
var t324=SdfKeep(t213,SdfScope((SdfFrame t224)=>{
var t250=SdfKeep(t224,SdfScope((SdfFrame t225)=>{
var t226=SdfN(10UL,8,false);
var t227=SdfN(32UL,8,false);
var t228=SdfN(32UL,8,false);
var t229=SdfN(61UL,8,false);
var t230=SdfN(32UL,8,false);
var t231=SdfN(104UL,8,false);
var t232=SdfN(101UL,8,false);
var t233=SdfN(108UL,8,false);
var t234=SdfN(112UL,8,false);
var t235=SdfN(58UL,8,false);
var t236=SdfN(32UL,8,false);
var t237=SdfBytes(new SdfValue[]{t226,t227,t228,t229,t230,t231,t232,t233,t234,t235,t236});
var t249=SdfKeep(t225,SdfScope((SdfFrame t238)=>{
var t239=v323;
var t240=SdfGet(t239,0);
var t241=SdfGet(t240,0);
var t242=SdfN(18446744073709551615UL,64,false);
var t243=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t241,t242);
if(SdfTag(t243)=="ok"){return SdfScope((SdfFrame t244)=>{
var v326=SdfKeep(t244,SdfMove(SdfGet(t243,0)));
var t245=v326;
return t245;
});}
if(SdfTag(t243)=="err"){return SdfScope((SdfFrame t246)=>{
var v327=SdfKeep(t246,SdfMove(SdfGet(t243,0)));
var t247=SdfText("invalid-text");
var t248=SdfPackFresh("err", new SdfValue[]{t247});
SdfExit("return",0,t248);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t237,t249);
}));
var t323=SdfKeep(t224,SdfScope((SdfFrame t251)=>{
return SdfScope((SdfFrame t252)=>{
var t253=SdfBytes(new SdfValue[]{});
var v328=SdfKeep(t252,SdfMove(t253));
var t254=SdfBool(true);
var v331=SdfKeep(t252,SdfMove(t254));
var t255=v323;
var t256=SdfGet(t255,1);
SdfEach(t256,330,(SdfValue t257)=>{
return SdfScope((SdfFrame t258)=>{
var v329=SdfKeep(t258,SdfMove(t257));
var t318=SdfKeep(t258,SdfScope((SdfFrame t259)=>{
var t269=SdfKeep(t259,SdfScope((SdfFrame t260)=>{
var t261=v328;
var t268=SdfKeep(t260,SdfScope((SdfFrame t262)=>{
var t263=v331;
if(SdfTest(t263)){return SdfScope((SdfFrame t264)=>{
var t265=SdfBytes(new SdfValue[]{});
return t265;
});}
return SdfScope((SdfFrame t266)=>{
var t267=SdfBytes(new SdfValue[]{});
return t267;
});
}));
return SdfConcatBytes(t261,t268);
}));
var t317=SdfKeep(t259,SdfScope((SdfFrame t270)=>{
var t306=SdfKeep(t270,SdfScope((SdfFrame t271)=>{
var t286=SdfKeep(t271,SdfScope((SdfFrame t272)=>{
var t273=SdfN(10UL,8,false);
var t274=SdfBytes(new SdfValue[]{t273});
var t285=SdfKeep(t272,SdfScope((SdfFrame t275)=>{
var t276=v329;
var t277=SdfGet(t276,0);
var t278=v296;
var t279=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(t277,t278);
if(SdfTag(t279)=="ok"){return SdfScope((SdfFrame t280)=>{
var v332=SdfKeep(t280,SdfMove(SdfGet(t279,0)));
var t281=v332;
return t281;
});}
if(SdfTag(t279)=="err"){return SdfScope((SdfFrame t282)=>{
var v333=SdfKeep(t282,SdfMove(SdfGet(t279,0)));
var t283=v333;
var t284=SdfPackFresh("err", new SdfValue[]{t283});
SdfExit("return",0,t284);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t274,t285);
}));
var t287=SdfN(10UL,8,false);
var t288=SdfN(32UL,8,false);
var t289=SdfN(32UL,8,false);
var t290=SdfN(61UL,8,false);
var t291=SdfN(32UL,8,false);
var t292=SdfN(114UL,8,false);
var t293=SdfN(101UL,8,false);
var t294=SdfN(112UL,8,false);
var t295=SdfN(108UL,8,false);
var t296=SdfN(97UL,8,false);
var t297=SdfN(99UL,8,false);
var t298=SdfN(101UL,8,false);
var t299=SdfN(109UL,8,false);
var t300=SdfN(101UL,8,false);
var t301=SdfN(110UL,8,false);
var t302=SdfN(116UL,8,false);
var t303=SdfN(58UL,8,false);
var t304=SdfN(32UL,8,false);
var t305=SdfBytes(new SdfValue[]{t287,t288,t289,t290,t291,t292,t293,t294,t295,t296,t297,t298,t299,t300,t301,t302,t303,t304});
return SdfConcatBytes(t286,t305);
}));
var t316=SdfKeep(t270,SdfScope((SdfFrame t307)=>{
var t308=v329;
var t309=SdfGet(t308,1);
var t310=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t309);
if(SdfTag(t310)=="ok"){return SdfScope((SdfFrame t311)=>{
var v334=SdfKeep(t311,SdfMove(SdfGet(t310,0)));
var t312=v334;
return t312;
});}
if(SdfTag(t310)=="err"){return SdfScope((SdfFrame t313)=>{
var v335=SdfKeep(t313,SdfMove(SdfGet(t310,0)));
var t314=v335;
var t315=SdfPackFresh("err", new SdfValue[]{t314});
SdfExit("return",0,t315);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t306,t316);
}));
return SdfConcatBytes(t269,t317);
}));
v328=t318;
var t319=SdfBool(false);
v331=t319;
return SdfUnit();
});
});
var t320=v328;
var t321=SdfBytes(new SdfValue[]{});
var t322=SdfConcatBytes(t320,t321);
return t322;
});
}));
return SdfConcatBytes(t250,t323);
}));
return SdfConcatBytes(t223,t324);
}));
v322=t325;
var t326=SdfBool(false);
v325=t326;
return SdfUnit();
});
});
var t327=v322;
var t328=SdfBytes(new SdfValue[]{});
var t329=SdfConcatBytes(t327,t328);
return t329;
});
}));
return SdfConcatBytes(t204,t330);
}));
return SdfPackFresh("ok", new SdfValue[]{t331});
}));
return t332;
}));
});
});}
private static SdfValue SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277(SdfValue v337,SdfValue v338){return SdfFunction(()=>{
return SdfScope((SdfFrame entry)=>{
v337=SdfKeep(entry,v337);
v338=SdfKeep(entry,v338);
return SdfKeep(entry,SdfScope((SdfFrame t0)=>{
var t38=SdfKeep(t0,SdfScope((SdfFrame t1)=>{
var t37=SdfKeep(t1,SdfScope((SdfFrame t2)=>{
return SdfScope((SdfFrame t3)=>{
var t4=SdfBytes(new SdfValue[]{});
var v339=SdfKeep(t3,SdfMove(t4));
var t5=SdfBool(true);
var v342=SdfKeep(t3,SdfMove(t5));
var t6=v337;
var t7=SdfGet(t6,0);
SdfEach(t7,341,(SdfValue t8)=>{
return SdfScope((SdfFrame t9)=>{
var v340=SdfKeep(t9,SdfMove(t8));
var t32=SdfKeep(t9,SdfScope((SdfFrame t10)=>{
var t21=SdfKeep(t10,SdfScope((SdfFrame t11)=>{
var t12=v339;
var t20=SdfKeep(t11,SdfScope((SdfFrame t13)=>{
var t14=v342;
if(SdfTest(t14)){return SdfScope((SdfFrame t15)=>{
var t16=SdfBytes(new SdfValue[]{});
return t16;
});}
return SdfScope((SdfFrame t17)=>{
var t18=SdfN(10UL,8,false);
var t19=SdfBytes(new SdfValue[]{t18});
return t19;
});
}));
return SdfConcatBytes(t12,t20);
}));
var t31=SdfKeep(t10,SdfScope((SdfFrame t22)=>{
var t23=v340;
var t24=v338;
var t25=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235(t23,t24);
if(SdfTag(t25)=="ok"){return SdfScope((SdfFrame t26)=>{
var v343=SdfKeep(t26,SdfMove(SdfGet(t25,0)));
var t27=v343;
return t27;
});}
if(SdfTag(t25)=="err"){return SdfScope((SdfFrame t28)=>{
var v344=SdfKeep(t28,SdfMove(SdfGet(t25,0)));
var t29=v344;
var t30=SdfPackFresh("err", new SdfValue[]{t29});
SdfExit("return",0,t30);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t21,t31);
}));
v339=t32;
var t33=SdfBool(false);
v342=t33;
return SdfUnit();
});
});
var t34=v339;
var t35=SdfBytes(new SdfValue[]{});
var t36=SdfConcatBytes(t34,t35);
return t36;
});
}));
return SdfPackFresh("ok", new SdfValue[]{t37});
}));
return t38;
}));
});
});}
public static SdfValue SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman(SdfValue v346,SdfValue v347){return SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhumanNativeParameters(v346,SdfSequence1Unbox(v347));}
internal static SdfValue SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhumanNativeParameters(SdfValue v346,SdfRecord1[] s347){// checked non-owning native completion
var t0=v346;
var t1=s347;
var t2=SdfSequence1Box(t1);
var t3=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277(t0,t2);
SdfValue t4;
if(SdfTag(t3)=="ok"){
var v348=SdfGet(t3,0);
var t5=v348;
t4=t5;
}
else if(SdfTag(t3)=="err"){
var v349=SdfGet(t3,0);
var t6=v349;
var t7=SdfPackFresh("err", new SdfValue[]{t6});
return t7;
}
else{throw new SdfTrap();}
var t8=SdfN((ulong)18446744073709551615UL,64,false);
var t9=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t4,t8);
SdfValue t10;
if(SdfTag(t9)=="ok"){
var v350=SdfGet(t9,0);
var t11=v350;
t10=t11;
}
else if(SdfTag(t9)=="err"){
var v351=SdfGet(t9,0);
var t12=SdfText("invalid-text");
var t13=SdfPackFresh("err", new SdfValue[]{t12});
return t13;
}
else{throw new SdfTrap();}
var t14=SdfPackFresh("ok", new SdfValue[]{t10});
return t14;
}
public static SdfValue SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson(SdfValue v353,SdfValue v354){return SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjsonNativeParameters(v353,SdfSequence1Unbox(v354));}
internal static SdfValue SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjsonNativeParameters(SdfValue v353,SdfRecord1[] s354){// checked non-owning native completion
var t0=v353;
var t1=s354;
var t2=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212NativeParameters(t0,t1);
SdfValue t3;
if(SdfTag(t2)=="ok"){
var v355=SdfGet(t2,0);
var t4=v355;
t3=t4;
}
else if(SdfTag(t2)=="err"){
var v356=SdfGet(t2,0);
var t5=v356;
var t6=SdfPackFresh("err", new SdfValue[]{t5});
return t6;
}
else{throw new SdfTrap();}
var t7=SdfN((ulong)18446744073709551615UL,64,false);
var t8=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t3,t7);
SdfValue t9;
if(SdfTag(t8)=="ok"){
var v357=SdfGet(t8,0);
var t10=v357;
t9=t10;
}
else if(SdfTag(t8)=="err"){
var v358=SdfGet(t8,0);
var t11=SdfText("invalid-text");
var t12=SdfPackFresh("err", new SdfValue[]{t11});
return t12;
}
else{throw new SdfTrap();}
var t13=SdfPackFresh("ok", new SdfValue[]{t9});
return t13;
}
public static SdfValue SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(SdfValue v360){// checked non-owning native completion
var t0=v360;
Console.WriteLine(SdfString(t0));
return SdfUnit();
}
}

#nullable enable
public sealed record MessageArg{public required string Name {get;init;}public required string ValueValue {get;init;}}
public sealed record Message{public required string Fallback {get;init;}public required SdfPresence<string> Key {get;init;}public required MessageArg[] Arguments {get;init;}}
public sealed record Label{public required global::provenance.Location Location {get;init;}public required SdfPresence<Message> Message {get;init;}}
public sealed record TextEdit{public required global::provenance.Location Location {get;init;}public required string Replacement {get;init;}}
public sealed record SuggestedFix{public required Message Message {get;init;}public required TextEdit[] Edits {get;init;}}
public sealed record Diagnostic{public required string Severity {get;init;}public required SdfPresence<string> Code {get;init;}public required Message Message {get;init;}public required SdfPresence<global::provenance.Location> Primary {get;init;}public required Label[] Labels {get;init;}public required Message[] Notes {get;init;}public required SuggestedFix[] Fixes {get;init;}}
public sealed record DiagnosticSet{public required Diagnostic[] Diagnostics {get;init;}}
public sealed record SourceSnapshot{public required string Source {get;init;}public required byte[] Input {get;init;}}
internal static class SdfProjection{
private static void Guard(int depth){if((ulong)depth>128UL)throw new SdfTrap();}
private static string Text(string? v){if(v is null)throw new SdfTrap();for(int i=0;i<v.Length;i++){if(char.IsHighSurrogate(v[i])){if(++i>=v.Length||!char.IsLowSurrogate(v[i]))throw new SdfTrap();}else if(char.IsLowSurrogate(v[i]))throw new SdfTrap();}return v;}
internal static SdfValue To0(SdfUnitValue v,int d=0){Guard(d);return SdfUnit();}
internal static SdfUnitValue From0(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"unit",0,false,0,false);return new SdfUnitValue();}
internal static SdfValue To1(string v,int d=0){Guard(d);return SdfText(Text(v));}
internal static string From1(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"string",0,false,0,false);return Text(SdfString(v));}
internal static SdfValue To2(ulong v,int d=0){Guard(d);return SdfN(v,64, false);}
internal static ulong From2(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"int",0,false,64,false);return (ulong)SdfInteger(v);}
internal static SdfValue To3(SdfPresence<string> v,int d=0){Guard(d);return v.HasValue?SdfPackFresh("some",new SdfValue[]{To1(v.Value!,d)}):SdfNone();}
internal static SdfPresence<string> From3(SdfValue v,int d=0){Guard(d);if(v is null)throw new SdfTrap();if(SdfTag(v)=="none"){SdfCheckShape(v,"none",0,false,0,false);}else{SdfCheckShape(v,"some",1,false,0,false);}return SdfTag(v)=="none"?new SdfPresence<string>(false,default):new SdfPresence<string>(true,From1(SdfGet(v,0),d));}
internal static SdfValue To4(SdfPresence<Message> v,int d=0){Guard(d);return v.HasValue?SdfPackFresh("some",new SdfValue[]{To16(v.Value!,d)}):SdfNone();}
internal static SdfPresence<Message> From4(SdfValue v,int d=0){Guard(d);if(v is null)throw new SdfTrap();if(SdfTag(v)=="none"){SdfCheckShape(v,"none",0,false,0,false);}else{SdfCheckShape(v,"some",1,false,0,false);}return SdfTag(v)=="none"?new SdfPresence<Message>(false,default):new SdfPresence<Message>(true,From16(SdfGet(v,0),d));}
internal static SdfValue To5(SdfPresence<global::provenance.TextRange> v,int d=0){Guard(d);return v.HasValue?SdfPackFresh("some",new SdfValue[]{To24(v.Value!,d)}):SdfNone();}
internal static SdfPresence<global::provenance.TextRange> From5(SdfValue v,int d=0){Guard(d);if(v is null)throw new SdfTrap();if(SdfTag(v)=="none"){SdfCheckShape(v,"none",0,false,0,false);}else{SdfCheckShape(v,"some",1,false,0,false);}return SdfTag(v)=="none"?new SdfPresence<global::provenance.TextRange>(false,default):new SdfPresence<global::provenance.TextRange>(true,From24(SdfGet(v,0),d));}
internal static SdfValue To6(SdfPresence<global::provenance.Location> v,int d=0){Guard(d);return v.HasValue?SdfPackFresh("some",new SdfValue[]{To25(v.Value!,d)}):SdfNone();}
internal static SdfPresence<global::provenance.Location> From6(SdfValue v,int d=0){Guard(d);if(v is null)throw new SdfTrap();if(SdfTag(v)=="none"){SdfCheckShape(v,"none",0,false,0,false);}else{SdfCheckShape(v,"some",1,false,0,false);}return SdfTag(v)=="none"?new SdfPresence<global::provenance.Location>(false,default):new SdfPresence<global::provenance.Location>(true,From25(SdfGet(v,0),d));}
internal static SdfProgram.SdfRecord0[] ToNative7(MessageArg[] v,int d=0){Guard(d);if(v is null)throw new SdfTrap();var a=v.Length==0?Array.Empty<SdfProgram.SdfRecord0>():new SdfProgram.SdfRecord0[v.Length];for(int i=0;i<a.Length;i++)a[i]=ToNative15(v[i],d);return a;}
internal static MessageArg[] FromNative7(SdfProgram.SdfRecord0[] v,int d=0){Guard(d);var a=new MessageArg[v.Length];for(int i=0;i<a.Length;i++)a[i]=FromNative15(v[i],d);return a;}
internal static SdfValue To7(MessageArg[] v,int d=0){Guard(d);if(v is null)throw new SdfTrap();var result=new SdfValue[v.Length];for(int i=0;i<result.Length;i++)result[i]=To15(v[i],d);return SdfPackFresh("sequence",result);}
internal static MessageArg[] From7(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"sequence",0,true,0,false);var result=new MessageArg[(int)SdfSequenceLength(v)];for(int i=0;i<result.Length;i++)result[i]=From15(SdfGet(v,i),d);return result;}
internal static SdfValue To8(Message[] v,int d=0){Guard(d);if(v is null)throw new SdfTrap();var result=new SdfValue[v.Length];for(int i=0;i<result.Length;i++)result[i]=To16(v[i],d);return SdfPackFresh("sequence",result);}
internal static Message[] From8(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"sequence",0,true,0,false);var result=new Message[(int)SdfSequenceLength(v)];for(int i=0;i<result.Length;i++)result[i]=From16(SdfGet(v,i),d);return result;}
internal static SdfValue To9(Label[] v,int d=0){Guard(d);if(v is null)throw new SdfTrap();var result=new SdfValue[v.Length];for(int i=0;i<result.Length;i++)result[i]=To17(v[i],d);return SdfPackFresh("sequence",result);}
internal static Label[] From9(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"sequence",0,true,0,false);var result=new Label[(int)SdfSequenceLength(v)];for(int i=0;i<result.Length;i++)result[i]=From17(SdfGet(v,i),d);return result;}
internal static SdfValue To10(TextEdit[] v,int d=0){Guard(d);if(v is null)throw new SdfTrap();var result=new SdfValue[v.Length];for(int i=0;i<result.Length;i++)result[i]=To18(v[i],d);return SdfPackFresh("sequence",result);}
internal static TextEdit[] From10(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"sequence",0,true,0,false);var result=new TextEdit[(int)SdfSequenceLength(v)];for(int i=0;i<result.Length;i++)result[i]=From18(SdfGet(v,i),d);return result;}
internal static SdfValue To11(SuggestedFix[] v,int d=0){Guard(d);if(v is null)throw new SdfTrap();var result=new SdfValue[v.Length];for(int i=0;i<result.Length;i++)result[i]=To19(v[i],d);return SdfPackFresh("sequence",result);}
internal static SuggestedFix[] From11(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"sequence",0,true,0,false);var result=new SuggestedFix[(int)SdfSequenceLength(v)];for(int i=0;i<result.Length;i++)result[i]=From19(SdfGet(v,i),d);return result;}
internal static SdfValue To12(Diagnostic[] v,int d=0){Guard(d);if(v is null)throw new SdfTrap();var result=new SdfValue[v.Length];for(int i=0;i<result.Length;i++)result[i]=To20(v[i],d);return SdfPackFresh("sequence",result);}
internal static Diagnostic[] From12(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"sequence",0,true,0,false);var result=new Diagnostic[(int)SdfSequenceLength(v)];for(int i=0;i<result.Length;i++)result[i]=From20(SdfGet(v,i),d);return result;}
internal static SdfProgram.SdfRecord1[] ToNative13(SourceSnapshot[] v,int d=0){Guard(d);if(v is null)throw new SdfTrap();var a=v.Length==0?Array.Empty<SdfProgram.SdfRecord1>():new SdfProgram.SdfRecord1[v.Length];for(int i=0;i<a.Length;i++)a[i]=ToNative22(v[i],d);return a;}
internal static SourceSnapshot[] FromNative13(SdfProgram.SdfRecord1[] v,int d=0){Guard(d);var a=new SourceSnapshot[v.Length];for(int i=0;i<a.Length;i++)a[i]=FromNative22(v[i],d);return a;}
internal static SdfValue To13(SourceSnapshot[] v,int d=0){Guard(d);if(v is null)throw new SdfTrap();var result=new SdfValue[v.Length];for(int i=0;i<result.Length;i++)result[i]=To22(v[i],d);return SdfPackFresh("sequence",result);}
internal static SourceSnapshot[] From13(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"sequence",0,true,0,false);var result=new SourceSnapshot[(int)SdfSequenceLength(v)];for(int i=0;i<result.Length;i++)result[i]=From22(SdfGet(v,i),d);return result;}
internal static SdfValue To14(SdfResult<string,string> v,int d=0){Guard(d);return v.IsOk?SdfPackFresh("ok",new SdfValue[]{To1(v.Value!,d)}):SdfPackFresh("err",new SdfValue[]{To1(v.Error!,d)});}
internal static SdfResult<string,string> From14(SdfValue v,int d=0){Guard(d);if(v is null)throw new SdfTrap();if(SdfTag(v)=="ok"){SdfCheckShape(v,"ok",1,false,0,false);}else{SdfCheckShape(v,"err",1,false,0,false);}return SdfTag(v)=="ok"?new SdfResult<string,string>(true,From1(SdfGet(v,0),d),default):new SdfResult<string,string>(false,default,From1(SdfGet(v,0),d));}
internal static SdfProgram.SdfRecord0 ToNative15(MessageArg v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return new SdfProgram.SdfRecord0(To1(v.Name,d),To1(v.ValueValue,d));}
internal static MessageArg FromNative15(SdfProgram.SdfRecord0 v,int d=0){Guard(d);return new MessageArg{Name=From1(v.F0,d),ValueValue=From1(v.F1,d)};}
internal static SdfValue To15(MessageArg v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",new SdfValue[]{To1((v??throw new SdfTrap()).Name,d),To1((v??throw new SdfTrap()).ValueValue,d)});}
internal static MessageArg From15(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",2,false,0,false);return new MessageArg{Name=From1(SdfGet(v,0),d),ValueValue=From1(SdfGet(v,1),d)};}
internal static SdfValue To16(Message v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message",new SdfValue[]{To1((v??throw new SdfTrap()).Fallback,d),To3((v??throw new SdfTrap()).Key,d),To7((v??throw new SdfTrap()).Arguments,d)});}
internal static Message From16(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message",3,false,0,false);return new Message{Fallback=From1(SdfGet(v,0),d),Key=From3(SdfGet(v,1),d),Arguments=From7(SdfGet(v,2),d)};}
internal static SdfValue To17(Label v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label",new SdfValue[]{To25((v??throw new SdfTrap()).Location,d),To4((v??throw new SdfTrap()).Message,d)});}
internal static Label From17(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label",2,false,0,false);return new Label{Location=From25(SdfGet(v,0),d),Message=From4(SdfGet(v,1),d)};}
internal static SdfValue To18(TextEdit v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit",new SdfValue[]{To25((v??throw new SdfTrap()).Location,d),To1((v??throw new SdfTrap()).Replacement,d)});}
internal static TextEdit From18(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit",2,false,0,false);return new TextEdit{Location=From25(SdfGet(v,0),d),Replacement=From1(SdfGet(v,1),d)};}
internal static SdfValue To19(SuggestedFix v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix",new SdfValue[]{To16((v??throw new SdfTrap()).Message,d),To10((v??throw new SdfTrap()).Edits,d)});}
internal static SuggestedFix From19(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix",2,false,0,false);return new SuggestedFix{Message=From16(SdfGet(v,0),d),Edits=From10(SdfGet(v,1),d)};}
internal static SdfValue To20(Diagnostic v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic",new SdfValue[]{To1((v??throw new SdfTrap()).Severity,d),To3((v??throw new SdfTrap()).Code,d),To16((v??throw new SdfTrap()).Message,d),To6((v??throw new SdfTrap()).Primary,d),To9((v??throw new SdfTrap()).Labels,d),To8((v??throw new SdfTrap()).Notes,d),To11((v??throw new SdfTrap()).Fixes,d)});}
internal static Diagnostic From20(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic",7,false,0,false);return new Diagnostic{Severity=From1(SdfGet(v,0),d),Code=From3(SdfGet(v,1),d),Message=From16(SdfGet(v,2),d),Primary=From6(SdfGet(v,3),d),Labels=From9(SdfGet(v,4),d),Notes=From8(SdfGet(v,5),d),Fixes=From11(SdfGet(v,6),d)};}
internal static SdfValue To21(DiagnosticSet v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet",new SdfValue[]{To12((v??throw new SdfTrap()).Diagnostics,d)});}
internal static DiagnosticSet From21(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet",1,false,0,false);return new DiagnosticSet{Diagnostics=From12(SdfGet(v,0),d)};}
internal static SdfProgram.SdfRecord1 ToNative22(SourceSnapshot v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return new SdfProgram.SdfRecord1(To1(v.Source,d),To26(v.Input,d));}
internal static SourceSnapshot FromNative22(SdfProgram.SdfRecord1 v,int d=0){Guard(d);return new SourceSnapshot{Source=From1(v.F0,d),Input=From26(v.F1,d)};}
internal static SdfValue To22(SourceSnapshot v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",new SdfValue[]{To1((v??throw new SdfTrap()).Source,d),To26((v??throw new SdfTrap()).Input,d)});}
internal static SourceSnapshot From22(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",2,false,0,false);return new SourceSnapshot{Source=From1(SdfGet(v,0),d),Input=From26(SdfGet(v,1),d)};}
internal static SdfValue To23(global::provenance.Position v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",new SdfValue[]{To2((v??throw new SdfTrap()).Offset,d),To2((v??throw new SdfTrap()).Line,d),To2((v??throw new SdfTrap()).Column,d)});}
internal static global::provenance.Position From23(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",3,false,0,false);return new global::provenance.Position{Offset=From2(SdfGet(v,0),d),Line=From2(SdfGet(v,1),d),Column=From2(SdfGet(v,2),d)};}
internal static SdfValue To24(global::provenance.TextRange v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",new SdfValue[]{To23((v??throw new SdfTrap()).Start,d),To23((v??throw new SdfTrap()).End,d)});}
internal static global::provenance.TextRange From24(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",2,false,0,false);return new global::provenance.TextRange{Start=From23(SdfGet(v,0),d),End=From23(SdfGet(v,1),d)};}
internal static SdfValue To25(global::provenance.Location v,int d=0){Guard(d);if(v is null)throw new SdfTrap();return SdfPackFresh("SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location",new SdfValue[]{To1((v??throw new SdfTrap()).Source,d),To2((v??throw new SdfTrap()).Start,d),To2((v??throw new SdfTrap()).End,d),To5((v??throw new SdfTrap()).Text,d),To26((v??throw new SdfTrap()).Bytes,d)});}
internal static global::provenance.Location From25(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location",5,false,0,false);return new global::provenance.Location{Source=From1(SdfGet(v,0),d),Start=From2(SdfGet(v,1),d),End=From2(SdfGet(v,2),d),Text=From5(SdfGet(v,3),d),Bytes=From26(SdfGet(v,4),d)};}
internal static SdfValue To26(byte[] v,int d=0){Guard(d);return SdfImportBytes(v??throw new SdfTrap());}
internal static byte[] From26(SdfValue v,int d=0){Guard(d);SdfCheckShape(v,"bytes",0,false,0,false);return SdfExportBytes(v);}
internal static SdfValue To26(ReadOnlySpan<byte> v,int d=0){Guard(d);return SdfImportBytes(v);}
}
public static partial class Api{public static Diagnostic MakeDiagnostic(string severity,SdfPresence<string> code,Message message,SdfPresence<global::provenance.Location> primary,Label[] labels,Message[] notes,SuggestedFix[] fixes){SdfValue SdfArg0;SdfArg0=SdfProjection.To1(severity);SdfValue SdfArg1;SdfArg1=SdfProjection.To3(code);SdfValue SdfArg2;SdfArg2=SdfProjection.To16(message);SdfValue SdfArg3;SdfArg3=SdfProjection.To6(primary);SdfValue SdfArg4;SdfArg4=SdfProjection.To9(labels);SdfValue SdfArg5;SdfArg5=SdfProjection.To8(notes);SdfValue SdfArg6;SdfArg6=SdfProjection.To11(fixes);var SdfResultValue=SdfProgram.SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(SdfArg0,SdfArg1,SdfArg2,SdfArg3,SdfArg4,SdfArg5,SdfArg6);return SdfProjection.From20(SdfResultValue);}}
public static partial class Api{public static DiagnosticSet MakeDiagnosticSet(Diagnostic[] diagnostics){SdfValue SdfArg0;SdfArg0=SdfProjection.To12(diagnostics);var SdfResultValue=SdfProgram.SdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(SdfArg0);return SdfProjection.From21(SdfResultValue);}}
public static partial class Api{public static Label MakeLabel(global::provenance.Location location,SdfPresence<Message> message){SdfValue SdfArg0;SdfArg0=SdfProjection.To25(location);SdfValue SdfArg1;SdfArg1=SdfProjection.To4(message);var SdfResultValue=SdfProgram.SdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(SdfArg0,SdfArg1);return SdfProjection.From17(SdfResultValue);}}
public static partial class Api{public static Message MakeMessage(string fallback,SdfPresence<string> key,MessageArg[] arguments){SdfValue SdfArg0;SdfArg0=SdfProjection.To1(fallback);SdfValue SdfArg1;SdfArg1=SdfProjection.To3(key);SdfProgram.SdfRecord0[] SdfArg2;SdfArg2=SdfProjection.ToNative7(arguments);var SdfResultValue=SdfProgram.SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessageNativeParameters(SdfArg0,SdfArg1,SdfArg2);return SdfProjection.From16(SdfResultValue);}}
public static partial class Api{public static MessageArg MakeMessageArg(string name,string value){SdfValue SdfArg0;SdfArg0=SdfProjection.To1(name);SdfValue SdfArg1;SdfArg1=SdfProjection.To1(value);var SdfResultValue=SdfProgram.SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArgNativeRecord(SdfArg0,SdfArg1);return SdfProjection.FromNative15(SdfResultValue);}}
public static partial class Api{public static SourceSnapshot MakeSourceSnapshot(string source,byte[] input){SdfValue SdfArg0;SdfArg0=SdfProjection.To1(source);SdfValue SdfArg1;SdfArg1=SdfProjection.To26(input);var SdfResultValue=SdfProgram.SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshotNativeRecord(SdfArg0,SdfNativeBytes.Unbox(SdfArg1));return SdfProjection.FromNative22(SdfResultValue);}}
public static partial class Api{public static SuggestedFix MakeSuggestedFix(Message message,TextEdit[] edits){SdfValue SdfArg0;SdfArg0=SdfProjection.To16(message);SdfValue SdfArg1;SdfArg1=SdfProjection.To10(edits);var SdfResultValue=SdfProgram.SdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(SdfArg0,SdfArg1);return SdfProjection.From19(SdfResultValue);}}
public static partial class Api{public static TextEdit MakeTextEdit(global::provenance.Location location,string replacement){SdfValue SdfArg0;SdfArg0=SdfProjection.To25(location);SdfValue SdfArg1;SdfArg1=SdfProjection.To1(replacement);var SdfResultValue=SdfProgram.SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(SdfArg0,SdfArg1);return SdfProjection.From18(SdfResultValue);}}
public static partial class Api{public static SdfResult<string,string> RenderHuman(DiagnosticSet diagnostics,SourceSnapshot[] snapshots){SdfValue SdfArg0;SdfArg0=SdfProjection.To21(diagnostics);SdfProgram.SdfRecord1[] SdfArg1;SdfArg1=SdfProjection.ToNative13(snapshots);var SdfResultValue=SdfProgram.SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhumanNativeParameters(SdfArg0,SdfArg1);return SdfProjection.From14(SdfResultValue);}}
public static partial class Api{public static SdfResult<string,string> RenderJson(DiagnosticSet diagnostics,SourceSnapshot[] snapshots){SdfValue SdfArg0;SdfArg0=SdfProjection.To21(diagnostics);SdfProgram.SdfRecord1[] SdfArg1;SdfArg1=SdfProjection.ToNative13(snapshots);var SdfResultValue=SdfProgram.SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjsonNativeParameters(SdfArg0,SdfArg1);return SdfProjection.From14(SdfResultValue);}}
public static partial class Api{public static SdfUnitValue WriteConsole(string text){SdfValue SdfArg0;SdfArg0=SdfProjection.To1(text);var SdfResultValue=SdfProgram.SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(SdfArg0);return SdfProjection.From0(SdfResultValue);}}

public static partial class SdfProgram {
    public static SdfValue SdfBtSnapshot(SdfValue source,SdfValue maximum) {
        ulong n=SdfByteLength(source);
        if(n>SdfU64(maximum))return SdfPack("err",new[]{SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(SdfN(n.ToString(),64,false),maximum)});
        return SdfPack("ok",new[]{SdfDetach(source)});
    }
    public static SdfValue SdfBtDecode(SdfValue source,SdfValue maximum) {
        ulong length=SdfByteLength(source);
        if(length>SdfU64(maximum))return SdfPack("err",new[]{SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(SdfN(length.ToString(),64,false),maximum)});
        var chars=new System.Text.StringBuilder();
        for(ulong i=0;i<length;){
            ulong start=i;int a=SdfReadByte(source,i++),width=0,scalar=a,low=0x80,high=0xbf;
            if(a<0x80)width=0;
            else if(a>=0xc2&&a<=0xdf){width=1;scalar=a&31;}
            else if(a>=0xe0&&a<=0xef){width=2;scalar=a&15;if(a==0xe0)low=0xa0;if(a==0xed)high=0x9f;}
            else if(a>=0xf0&&a<=0xf4){width=3;scalar=a&7;if(a==0xf0)low=0x90;if(a==0xf4)high=0x8f;}
            else return SdfPack("err",new[]{SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfN(start.ToString(),64,false))});
            if((ulong)width>length-i)return SdfPack("err",new[]{SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfN(start.ToString(),64,false))});
            for(int j=0;j<width;j++){
                int next=SdfReadByte(source,i++);
                if(next<(j==0?low:0x80)||next>(j==0?high:0xbf))return SdfPack("err",new[]{SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfN(start.ToString(),64,false))});
                scalar=(scalar<<6)|(next&63);
            }
            if(scalar<=0xffff)chars.Append((char)scalar);else {scalar-=0x10000;chars.Append((char)(0xd800+(scalar>>10)));chars.Append((char)(0xdc00+(scalar&1023)));}
        }
        return SdfPack("ok",new[]{SdfText(chars.ToString())});
    }
    public static SdfValue SdfBtEncode(SdfValue source,SdfValue maximum) {
        // Count in UInt64 before allocating: native Int32 byte-count APIs can overflow.
        string input=SdfString(source);
        ulong length=0;
        for(int i=0;i<input.Length;i++) {
            int c=input[i];
            if(c<0x80)length++;
            else if(c<0x800)length+=2;
            else if(c>=0xd800&&c<=0xdbff) {
                if(i+1>=input.Length||input[i+1]<0xdc00||input[i+1]>0xdfff)return SdfFail();
                i++;length+=4;
            } else if(c>=0xdc00&&c<=0xdfff)return SdfFail();
            else length+=3;
        }
        if(length>SdfU64(maximum))return SdfPack("err",new[]{SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(SdfN(length.ToString(),64,false),maximum)});
        if(length>(ulong)Array.MaxLength)return SdfFail();
        var encoding=new System.Text.UTF8Encoding(false,true);
        var bytes=encoding.GetBytes(input);
        return SdfPack("ok",new[]{SdfImportBytes(bytes)});
    }
}
