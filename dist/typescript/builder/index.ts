import { SdfValue,SdfCell,SdfFrame,SdfTransfer,SdfTrap,SdfConcatBytes,SdfUnit,SdfBool,SdfText,SdfFail,SdfN,SdfTest,SdfPack,SdfGet,SdfTag,SdfEqual,SdfRecursive,SdfLayout,SdfShapeCheck,SdfValidate,SdfOp,SdfConvert,SdfLen,SdfAt,SdfKeep,SdfMove,SdfDrop,SdfScope,SdfFunction,SdfExit,SdfFinally,SdfToken,SdfLoop,SdfEach,SdfBytes,SdfNativeBytesImport,SdfNativeBytesExport,SdfBounds,SdfSlice,SdfDetach,SdfShares,SdfLive,SdfBufferLen,SdfRead,SdfWrite,SdfView,SdfAlloc,SdfOpaque,SdfRaw,SdfOwn,SdfTake,SdfNative,SdfObserve,SdfDispatch,SdfU64,SdfByteLength,SdfReadByte,SdfWriteByte,SdfAdd64,SdfSub64,SdfGenerate,SdfF32,SdfF64,SdfFloat,SdfFloatBits,SdfFloatValue,SdfFloatOp,SdfIntegerFloat,SdfNumericConvert,SdfCheckInteger,SdfFloatInteger,SdfFloatChecked,SdfIntegerChecked,SdfCallablePack,SdfCallableUnpack,SdfPresence,SdfResult } from "@sdf/provenance-runtime";
import * as SdfDepprovenance from "@sdf/provenance";

function SdfShape(t:number,v:SdfValue):SdfLayout { switch(t){case 0:if(SdfTag(v)=="unit"){return SdfShapeCheck(v,"unit",false,[],false,0,false);}
SdfFail();break;case 1:if(SdfTag(v)=="bool"){return SdfShapeCheck(v,"bool",false,[],false,0,false);}
SdfFail();break;case 2:if(SdfTag(v)=="string"){return SdfShapeCheck(v,"string",false,[],false,0,false);}
SdfFail();break;case 3:if(SdfTag(v)=="int"){return SdfShapeCheck(v,"int",false,[],false,8,false);}
SdfFail();break;case 4:if(SdfTag(v)=="int"){return SdfShapeCheck(v,"int",false,[],false,64,false);}
SdfFail();break;case 5:if(SdfTag(v)=="none"){return SdfShapeCheck(v,"none",false,[],false,0,false);}
if(SdfTag(v)=="some"){return SdfShapeCheck(v,"some",false,[2],false,0,false);}
SdfFail();break;case 6:if(SdfTag(v)=="none"){return SdfShapeCheck(v,"none",false,[],false,0,false);}
if(SdfTag(v)=="some"){return SdfShapeCheck(v,"some",false,[32],false,0,false);}
SdfFail();break;case 7:if(SdfTag(v)=="none"){return SdfShapeCheck(v,"none",false,[],false,0,false);}
if(SdfTag(v)=="some"){return SdfShapeCheck(v,"some",false,[41],false,0,false);}
SdfFail();break;case 8:if(SdfTag(v)=="none"){return SdfShapeCheck(v,"none",false,[],false,0,false);}
if(SdfTag(v)=="some"){return SdfShapeCheck(v,"some",false,[42],false,0,false);}
SdfFail();break;case 9:if(SdfTag(v)=="sequence"){return SdfShapeCheck(v,"sequence",false,[31],true,0,false);}
SdfFail();break;case 10:if(SdfTag(v)=="sequence"){return SdfShapeCheck(v,"sequence",false,[32],true,0,false);}
SdfFail();break;case 11:if(SdfTag(v)=="sequence"){return SdfShapeCheck(v,"sequence",false,[33],true,0,false);}
SdfFail();break;case 12:if(SdfTag(v)=="sequence"){return SdfShapeCheck(v,"sequence",false,[34],true,0,false);}
SdfFail();break;case 13:if(SdfTag(v)=="sequence"){return SdfShapeCheck(v,"sequence",false,[35],true,0,false);}
SdfFail();break;case 14:if(SdfTag(v)=="sequence"){return SdfShapeCheck(v,"sequence",false,[36],true,0,false);}
SdfFail();break;case 15:if(SdfTag(v)=="sequence"){return SdfShapeCheck(v,"sequence",false,[38],true,0,false);}
SdfFail();break;case 16:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[2],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[2],false,0,false);}
SdfFail();break;case 17:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[2],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[29],false,0,false);}
SdfFail();break;case 18:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[39],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[2],false,0,false);}
SdfFail();break;case 19:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[40],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[2],false,0,false);}
SdfFail();break;case 20:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[42],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[2],false,0,false);}
SdfFail();break;case 21:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[43],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[30],false,0,false);}
SdfFail();break;case 22:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[44],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[30],false,0,false);}
SdfFail();break;case 23:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[45],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[2],false,0,false);}
SdfFail();break;case 24:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[45],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[27],false,0,false);}
SdfFail();break;case 25:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[45],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[29],false,0,false);}
SdfFail();break;case 26:if(SdfTag(v)=="ok"){return SdfShapeCheck(v,"ok",false,[45],false,0,false);}
if(SdfTag(v)=="err"){return SdfShapeCheck(v,"err",false,[30],false,0,false);}
SdfFail();break;case 27:if(SdfTag(v)=="SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit"){return SdfShapeCheck(v,"SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit",false,[4,4],false,0,false);}
SdfFail();break;case 28:if(SdfTag(v)=="SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset"){return SdfShapeCheck(v,"SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset",false,[4],false,0,false);}
SdfFail();break;case 29:if(SdfTag(v)=="MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit"){return SdfShapeCheck(v,"MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit",false,[27],false,0,false);}
if(SdfTag(v)=="MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8"){return SdfShapeCheck(v,"MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8",false,[28],false,0,false);}
SdfFail();break;case 30:if(SdfTag(v)=="MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator"){return SdfShapeCheck(v,"MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator",false,[28],false,0,false);}
if(SdfTag(v)=="MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul"){return SdfShapeCheck(v,"MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul",false,[28],false,0,false);}
if(SdfTag(v)=="MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text"){return SdfShapeCheck(v,"MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text",false,[29],false,0,false);}
if(SdfTag(v)=="MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit"){return SdfShapeCheck(v,"MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit",false,[27],false,0,false);}
SdfFail();break;case 31:if(SdfTag(v)=="SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg"){return SdfShapeCheck(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",false,[2,2],false,0,false);}
SdfFail();break;case 32:if(SdfTag(v)=="SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message"){return SdfShapeCheck(v,"SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message",false,[2,5,9],false,0,false);}
SdfFail();break;case 33:if(SdfTag(v)=="SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label"){return SdfShapeCheck(v,"SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label",false,[42,6],false,0,false);}
SdfFail();break;case 34:if(SdfTag(v)=="SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit"){return SdfShapeCheck(v,"SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit",false,[42,2],false,0,false);}
SdfFail();break;case 35:if(SdfTag(v)=="SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix"){return SdfShapeCheck(v,"SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix",false,[32,12],false,0,false);}
SdfFail();break;case 36:if(SdfTag(v)=="SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic"){return SdfShapeCheck(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic",false,[2,5,32,8,11,10,13],false,0,false);}
SdfFail();break;case 37:if(SdfTag(v)=="SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet"){return SdfShapeCheck(v,"SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet",false,[14],false,0,false);}
SdfFail();break;case 38:if(SdfTag(v)=="SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot"){return SdfShapeCheck(v,"SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",false,[2,45],false,0,false);}
SdfFail();break;case 39:if(SdfTag(v)=="SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72"){return SdfShapeCheck(v,"SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72",false,[42,8],false,0,false);}
SdfFail();break;case 40:if(SdfTag(v)=="SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position"){return SdfShapeCheck(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",false,[4,4,4],false,0,false);}
SdfFail();break;case 41:if(SdfTag(v)=="SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange"){return SdfShapeCheck(v,"SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",false,[40,40],false,0,false);}
SdfFail();break;case 42:if(SdfTag(v)=="SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location"){return SdfShapeCheck(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location",false,[2,4,4,7,45],false,0,false);}
SdfFail();break;case 43:if(SdfTag(v)=="SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string"){return SdfShapeCheck(v,"SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string",false,[2,4],false,0,false);}
SdfFail();break;case 44:if(SdfTag(v)=="SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes"){return SdfShapeCheck(v,"SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes",false,[45,4],false,0,false);}
SdfFail();break;case 45:if(SdfTag(v)=="bytes"){return SdfShapeCheck(v,"bytes",false,[],false,0,false);}
SdfFail();break;case 46:SdfFail();break;case 47:if(SdfTag(v)=="owner"){return SdfShapeCheck(v,"owner",false,[],false,0,false);}
SdfFail();break;}SdfFail();}
export function SdfProjectCheck0(v:SdfValue):SdfValue{return SdfValidate(v,0,128n,SdfShape);}
export function SdfProjectCheck1(v:SdfValue):SdfValue{return SdfValidate(v,2,128n,SdfShape);}
export function SdfProjectCheck2(v:SdfValue):SdfValue{return SdfValidate(v,4,128n,SdfShape);}
export function SdfProjectCheck3(v:SdfValue):SdfValue{return SdfValidate(v,5,128n,SdfShape);}
export function SdfProjectCheck4(v:SdfValue):SdfValue{return SdfValidate(v,6,128n,SdfShape);}
export function SdfProjectCheck5(v:SdfValue):SdfValue{return SdfValidate(v,7,128n,SdfShape);}
export function SdfProjectCheck6(v:SdfValue):SdfValue{return SdfValidate(v,8,128n,SdfShape);}
export function SdfProjectCheck7(v:SdfValue):SdfValue{return SdfValidate(v,9,128n,SdfShape);}
export function SdfProjectCheck8(v:SdfValue):SdfValue{return SdfValidate(v,10,128n,SdfShape);}
export function SdfProjectCheck9(v:SdfValue):SdfValue{return SdfValidate(v,11,128n,SdfShape);}
export function SdfProjectCheck10(v:SdfValue):SdfValue{return SdfValidate(v,12,128n,SdfShape);}
export function SdfProjectCheck11(v:SdfValue):SdfValue{return SdfValidate(v,13,128n,SdfShape);}
export function SdfProjectCheck12(v:SdfValue):SdfValue{return SdfValidate(v,14,128n,SdfShape);}
export function SdfProjectCheck13(v:SdfValue):SdfValue{return SdfValidate(v,15,128n,SdfShape);}
export function SdfProjectCheck14(v:SdfValue):SdfValue{return SdfValidate(v,16,128n,SdfShape);}
export function SdfProjectCheck15(v:SdfValue):SdfValue{return SdfValidate(v,31,128n,SdfShape);}
export function SdfProjectCheck16(v:SdfValue):SdfValue{return SdfValidate(v,32,128n,SdfShape);}
export function SdfProjectCheck17(v:SdfValue):SdfValue{return SdfValidate(v,33,128n,SdfShape);}
export function SdfProjectCheck18(v:SdfValue):SdfValue{return SdfValidate(v,34,128n,SdfShape);}
export function SdfProjectCheck19(v:SdfValue):SdfValue{return SdfValidate(v,35,128n,SdfShape);}
export function SdfProjectCheck20(v:SdfValue):SdfValue{return SdfValidate(v,36,128n,SdfShape);}
export function SdfProjectCheck21(v:SdfValue):SdfValue{return SdfValidate(v,37,128n,SdfShape);}
export function SdfProjectCheck22(v:SdfValue):SdfValue{return SdfValidate(v,38,128n,SdfShape);}
export function SdfProjectCheck23(v:SdfValue):SdfValue{return SdfValidate(v,40,128n,SdfShape);}
export function SdfProjectCheck24(v:SdfValue):SdfValue{return SdfValidate(v,41,128n,SdfShape);}
export function SdfProjectCheck25(v:SdfValue):SdfValue{return SdfValidate(v,42,128n,SdfShape);}
export function SdfProjectCheck26(v:SdfValue):SdfValue{return SdfValidate(v,45,128n,SdfShape);}
export function SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(v18:SdfValue,v19:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v18=SdfKeep(entry,v18);
v19=SdfKeep(entry,v19);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v18;
let t2=v19;
let t3=SdfPack("SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit", [t1,t2]);
return t3;
}));
});
});}
export function SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(v21:SdfValue,v22:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v21=SdfKeep(entry,v21);
v22=SdfKeep(entry,v22);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v21;
let t2=v22;
let t3=SdfPack("SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit", [t1,t2]);
let t4=SdfPack("MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit", [t3]);
return t4;
}));
});
});}
export function SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(v24:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v24=SdfKeep(entry,v24);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v24;
let t2=SdfPack("SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset", [t1]);
let t3=SdfPack("MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8", [t2]);
return t3;
}));
});
});}
export function SdfFF1_36_E3_17_sdf_2ebyte_5ftext1_18_snapshot(v25:SdfValue,v26:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v25=SdfKeep(entry,v25);
v26=SdfKeep(entry,v26);
return SdfKeep(entry,SdfNative([v25,v26],[2,0],(a:SdfValue[])=>{
return SdfBtSnapshot(a[0],a[1]);
}));
});
});}
export function SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(v28:SdfValue,v29:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v28=SdfKeep(entry,v28);
v29=SdfKeep(entry,v29);
return SdfKeep(entry,SdfNative([v28,v29],[0,0],(a:SdfValue[])=>{
return SdfBtDecode(a[0],a[1]);
}));
});
});}
export function SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(v31:SdfValue,v32:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v31=SdfKeep(entry,v31);
v32=SdfKeep(entry,v32);
return SdfKeep(entry,SdfNative([v31,v32],[0,0],(a:SdfValue[])=>{
return SdfBtEncode(a[0],a[1]);
}));
});
});}
export function SdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstring(v35:SdfValue,v36:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v35=SdfKeep(entry,v35);
v36=SdfKeep(entry,v36);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v35;
let t2=SdfBufferLen(t1);
let v37=SdfKeep(t0,SdfMove(t2));
let t3=SdfN("0",64,false);
let v38=SdfKeep(t0,SdfMove(t3));
SdfLoop("while",39,()=>{
return SdfScope((t4:SdfFrame)=>{
let t12=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t6=v38;
let t7=v37;
let t8=SdfOp("Less", [t6,t7]);
if(!SdfTest(t8)){return t8;}
let t9=v38;
let t10=v36;
let t11=SdfOp("LessEqual", [t9,t10]);
return t11;
}));
return t12;
});
},()=>{
return SdfScope((t13:SdfFrame)=>{
let t41=SdfKeep(t13,SdfScope((t14:SdfFrame)=>{
let t15=v35;
let t16=v38;
let t17=SdfRead(t15,t16);
let t18=SdfN("0",8,false);
let t19=SdfOp("Equal", [t17,t18]);
if(SdfTest(t19)){return SdfScope((t20:SdfFrame)=>{
let t39=SdfKeep(t20,SdfScope((t21:SdfFrame)=>{
let t22=v35;
let t23=SdfN("0",64,false);
let t24=v38;
let t25=SdfSlice(t22,t23,t24);
let t26=v36;
let t27=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t25,t26);
if(SdfTag(t27)=="ok"){return SdfScope((t28:SdfFrame)=>{
let v40=SdfKeep(t28,SdfMove(SdfGet(t27,0)));
let t29=v40;
let t30=v38;
let t31=SdfN("1",64,false);
let t32=SdfOp("CheckedAdd", [t30,t31]);
let t33=SdfPack("SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string", [t29,t32]);
let t34=SdfPack("ok", [t33]);
return t34;
});}
if(SdfTag(t27)=="err"){return SdfScope((t35:SdfFrame)=>{
let v41=SdfKeep(t35,SdfMove(SdfGet(t27,0)));
let t36=v41;
let t37=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text", [t36]);
let t38=SdfPack("err", [t37]);
return t38;
});}
return SdfFail();
}));
SdfExit("return",0,t39);
return SdfUnit();
});}
return SdfScope((t40:SdfFrame)=>{
return SdfUnit();
});
}));
SdfDrop(t41);
let t42=v38;
let t43=SdfN("1",64,false);
let t44=SdfOp("CheckedAdd", [t42,t43]);
v38=t44;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
let t45=v38;
let t46=SdfPack("SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset", [t45]);
let t47=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator", [t46]);
let t48=SdfPack("err", [t47]);
return t48;
}));
});
});}
export function SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstring(v43:SdfValue,v44:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v43=SdfKeep(entry,v43);
v44=SdfKeep(entry,v44);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v43;
let t2=SdfBufferLen(t1);
let v45=SdfKeep(t0,SdfMove(t2));
let t3=SdfN("0",64,false);
let v46=SdfKeep(t0,SdfMove(t3));
SdfLoop("while",47,()=>{
return SdfScope((t4:SdfFrame)=>{
let t12=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t6=v46;
let t7=v45;
let t8=SdfOp("Less", [t6,t7]);
if(!SdfTest(t8)){return t8;}
let t9=v46;
let t10=v44;
let t11=SdfOp("Less", [t9,t10]);
return t11;
}));
return t12;
});
},()=>{
return SdfScope((t13:SdfFrame)=>{
let t31=SdfKeep(t13,SdfScope((t14:SdfFrame)=>{
let t15=v43;
let t16=v46;
let t17=SdfRead(t15,t16);
let t18=SdfN("0",8,false);
let t19=SdfOp("Equal", [t17,t18]);
if(SdfTest(t19)){return SdfScope((t20:SdfFrame)=>{
let t21=v43;
let t22=SdfN("0",64,false);
let t23=v46;
let t24=SdfSlice(t21,t22,t23);
let t25=v46;
let t26=SdfN("1",64,false);
let t27=SdfOp("CheckedAdd", [t25,t26]);
let t28=SdfPack("SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes", [t24,t27]);
let t29=SdfPack("ok", [t28]);
SdfExit("return",0,t29);
return SdfUnit();
});}
return SdfScope((t30:SdfFrame)=>{
return SdfUnit();
});
}));
SdfDrop(t31);
let t32=v46;
let t33=SdfN("1",64,false);
let t34=SdfOp("CheckedAdd", [t32,t33]);
v46=t34;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
let t35=v46;
let t36=SdfPack("SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset", [t35]);
let t37=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator", [t36]);
let t38=SdfPack("err", [t37]);
return t38;
}));
});
});}
export function SdfFF1_56_E3_17_sdf_2ebyte_5ftext1_127_write_5fnative_5fc_5fstring(v49:SdfValue,v50:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v49=SdfKeep(entry,v49);
v50=SdfKeep(entry,v50);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v49;
let t2=SdfBufferLen(t1);
let v51=SdfKeep(t0,SdfMove(t2));
let t3=SdfN("0",64,false);
let v52=SdfKeep(t0,SdfMove(t3));
SdfLoop("while",53,()=>{
return SdfScope((t4:SdfFrame)=>{
let t5=v52;
let t6=v51;
let t7=SdfOp("Less", [t5,t6]);
return t7;
});
},()=>{
return SdfScope((t8:SdfFrame)=>{
let t21=SdfKeep(t8,SdfScope((t9:SdfFrame)=>{
let t10=v49;
let t11=v52;
let t12=SdfRead(t10,t11);
let t13=SdfN("0",8,false);
let t14=SdfOp("Equal", [t12,t13]);
if(SdfTest(t14)){return SdfScope((t15:SdfFrame)=>{
let t16=v52;
let t17=SdfPack("SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset", [t16]);
let t18=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul", [t17]);
let t19=SdfPack("err", [t18]);
SdfExit("return",0,t19);
return SdfUnit();
});}
return SdfScope((t20:SdfFrame)=>{
return SdfUnit();
});
}));
SdfDrop(t21);
let t22=v52;
let t23=SdfN("1",64,false);
let t24=SdfOp("CheckedAdd", [t22,t23]);
v52=t24;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
let t40=SdfKeep(t0,SdfScope((t25:SdfFrame)=>{
let t26=v51;
let t27=SdfN("1",64,false);
let t28=SdfOp("CheckedAdd", [t26,t27]);
let t29=v50;
let t30=SdfOp("Greater", [t28,t29]);
if(SdfTest(t30)){return SdfScope((t31:SdfFrame)=>{
let t32=v51;
let t33=SdfN("1",64,false);
let t34=SdfOp("CheckedAdd", [t32,t33]);
let t35=v50;
let t36=SdfPack("SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit", [t34,t35]);
let t37=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit", [t36]);
let t38=SdfPack("err", [t37]);
SdfExit("return",0,t38);
return SdfUnit();
});}
return SdfScope((t39:SdfFrame)=>{
return SdfUnit();
});
}));
SdfDrop(t40);
let t41=v51;
let t42=SdfN("1",64,false);
let t43=SdfOp("CheckedAdd", [t41,t42]);
SdfScope((t44:SdfFrame)=>{
let v54=SdfKeep(t44,SdfMove(SdfAlloc(t43,"18446744073709551615")));
let t45=SdfN("0",64,false);
let v55=SdfKeep(t44,SdfMove(t45));
SdfLoop("while",56,()=>{
return SdfScope((t46:SdfFrame)=>{
let t47=v55;
let t48=v51;
let t49=SdfOp("Less", [t47,t48]);
return t49;
});
},()=>{
return SdfScope((t50:SdfFrame)=>{
let t51=v55;
let t52=v49;
let t53=v55;
let t54=SdfRead(t52,t53);
SdfWrite(v54,t51,t54);
let t55=v55;
let t56=SdfN("1",64,false);
let t57=SdfOp("CheckedAdd", [t55,t56]);
v55=t57;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
let t58=v51;
let t59=SdfN("0",8,false);
SdfWrite(v54,t58,t59);
let t71=SdfKeep(t44,SdfScope((t60:SdfFrame)=>{
let t63=SdfKeep(t60,SdfScope((t61:SdfFrame)=>{
let t62=v50;
return SdfFF1_36_E3_17_sdf_2ebyte_5ftext1_18_snapshot(SdfView(v54,false),t62);
}));
if(SdfTag(t63)=="ok"){return SdfScope((t64:SdfFrame)=>{
let v57=SdfKeep(t64,SdfMove(SdfGet(t63,0)));
let t65=v57;
let t66=SdfPack("ok", [t65]);
return t66;
});}
if(SdfTag(t63)=="err"){return SdfScope((t67:SdfFrame)=>{
let v58=SdfKeep(t67,SdfMove(SdfGet(t63,0)));
let t68=v58;
let t69=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit", [t68]);
let t70=SdfPack("err", [t69]);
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
export function SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArg(v63:SdfValue,v64:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v63=SdfKeep(entry,v63);
v64=SdfKeep(entry,v64);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v63;
let t2=v64;
let t3=SdfPack("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg", [t1,t2]);
return t3;
}));
});
});}
export function SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage(v70:SdfValue,v71:SdfValue,v72:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v70=SdfKeep(entry,v70);
v71=SdfKeep(entry,v71);
v72=SdfKeep(entry,v72);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v70;
let t2=v71;
let t3=v72;
let t4=SdfPack("SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message", [t1,t2,t3]);
return t4;
}));
});
});}
export function SdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(v77:SdfValue,v78:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v77=SdfKeep(entry,v77);
v78=SdfKeep(entry,v78);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v77;
let t2=v78;
let t3=SdfPack("SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label", [t1,t2]);
return t3;
}));
});
});}
export function SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(v83:SdfValue,v84:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v83=SdfKeep(entry,v83);
v84=SdfKeep(entry,v84);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v83;
let t2=v84;
let t3=SdfPack("SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit", [t1,t2]);
return t3;
}));
});
});}
export function SdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(v89:SdfValue,v90:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v89=SdfKeep(entry,v89);
v90=SdfKeep(entry,v90);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v89;
let t2=v90;
let t3=SdfPack("SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix", [t1,t2]);
return t3;
}));
});
});}
export function SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(v100:SdfValue,v101:SdfValue,v102:SdfValue,v103:SdfValue,v104:SdfValue,v105:SdfValue,v106:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v100=SdfKeep(entry,v100);
v101=SdfKeep(entry,v101);
v102=SdfKeep(entry,v102);
v103=SdfKeep(entry,v103);
v104=SdfKeep(entry,v104);
v105=SdfKeep(entry,v105);
v106=SdfKeep(entry,v106);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v100;
let t2=v101;
let t3=v102;
let t4=v103;
let t5=v104;
let t6=v105;
let t7=v106;
let t8=SdfPack("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic", [t1,t2,t3,t4,t5,t6,t7]);
return t8;
}));
});
});}
export function SdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(v110:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v110=SdfKeep(entry,v110);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v110;
let t2=SdfPack("SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet", [t1]);
return t2;
}));
});
});}
export function SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot(v115:SdfValue,v116:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v115=SdfKeep(entry,v115);
v116=SdfKeep(entry,v116);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v115;
let t2=v116;
let t3=SdfPack("SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot", [t1,t2]);
return t3;
}));
});
});}
function SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(v118:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v118=SdfKeep(entry,v118);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v118;
let v119=SdfKeep(t0,SdfMove(t1));
let t2=SdfBytes([]);
let v120=SdfKeep(t0,SdfMove(t2));
SdfLoop("do",121,()=>{
return SdfScope((t3:SdfFrame)=>{
let t4=v119;
let t5=SdfN("0",64,false);
let t6=SdfOp("Greater", [t4,t5]);
return t6;
});
},()=>{
return SdfScope((t7:SdfFrame)=>{
let t8=SdfN("48",64,false);
let t9=v119;
let t10=SdfN("10",64,false);
let t11=SdfOp("CheckedRemainder", [t9,t10]);
let t12=SdfOp("CheckedAdd", [t8,t11]);
let t13=SdfConvert(t12,8,false);
let t14=SdfBytes([t13]);
let t15=v120;
let t16=SdfConcatBytes(t14,t15);
v120=t16;
let t17=v119;
let t18=SdfN("10",64,false);
let t19=SdfOp("CheckedDivide", [t17,t18]);
v119=t19;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
let t20=v120;
let t21=SdfPack("ok", [t20]);
return t21;
}));
});
});}
function SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(v123:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v123=SdfKeep(entry,v123);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t10=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t2=v123;
let t3=SdfN("18446744073709551615",64,false);
let t4=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t2,t3);
if(SdfTag(t4)=="ok"){return SdfScope((t5:SdfFrame)=>{
let v129=SdfKeep(t5,SdfMove(SdfGet(t4,0)));
let t6=v129;
return t6;
});}
if(SdfTag(t4)=="err"){return SdfScope((t7:SdfFrame)=>{
let v130=SdfKeep(t7,SdfMove(SdfGet(t4,0)));
let t8=SdfText("invalid-text");
let t9=SdfPack("err", [t8]);
SdfExit("return",0,t9);
return SdfUnit();
});}
return SdfFail();
}));
let v124=SdfKeep(t0,SdfMove(t10));
let t11=SdfN("34",8,false);
let t12=SdfBytes([t11]);
let v125=SdfKeep(t0,SdfMove(t12));
let t13=SdfN("0",64,false);
let v126=SdfKeep(t0,SdfMove(t13));
SdfLoop("while",127,()=>{
return SdfScope((t14:SdfFrame)=>{
let t15=v126;
let t16=v124;
let t17=SdfBufferLen(t16);
let t18=SdfOp("Less", [t15,t17]);
return t18;
});
},()=>{
return SdfScope((t19:SdfFrame)=>{
let t20=v124;
let t21=v126;
let t22=SdfRead(t20,t21);
let v128=SdfKeep(t19,SdfMove(t22));
let t107=SdfKeep(t19,SdfScope((t23:SdfFrame)=>{
let t24=v125;
let t106=SdfKeep(t23,SdfScope((t25:SdfFrame)=>{
let t26=v128;
let t27=SdfN("34",8,false);
let t28=SdfOp("Equal", [t26,t27]);
if(SdfTest(t28)){return SdfScope((t29:SdfFrame)=>{
let t30=SdfN("92",8,false);
let t31=SdfN("34",8,false);
let t32=SdfBytes([t30,t31]);
return t32;
});}
return SdfScope((t33:SdfFrame)=>{
let t105=SdfKeep(t33,SdfScope((t34:SdfFrame)=>{
let t35=v128;
let t36=SdfN("92",8,false);
let t37=SdfOp("Equal", [t35,t36]);
if(SdfTest(t37)){return SdfScope((t38:SdfFrame)=>{
let t39=SdfN("92",8,false);
let t40=SdfN("92",8,false);
let t41=SdfBytes([t39,t40]);
return t41;
});}
return SdfScope((t42:SdfFrame)=>{
let t104=SdfKeep(t42,SdfScope((t43:SdfFrame)=>{
let t44=v128;
let t45=SdfN("32",8,false);
let t46=SdfOp("Less", [t44,t45]);
if(SdfTest(t46)){return SdfScope((t47:SdfFrame)=>{
let t48=SdfN("92",8,false);
let t49=SdfN("117",8,false);
let t50=SdfN("48",8,false);
let t51=SdfN("48",8,false);
let t52=SdfBytes([t48,t49,t50,t51]);
let t53=SdfN("48",8,false);
let t54=SdfN("49",8,false);
let t55=SdfN("50",8,false);
let t56=SdfN("51",8,false);
let t57=SdfN("52",8,false);
let t58=SdfN("53",8,false);
let t59=SdfN("54",8,false);
let t60=SdfN("55",8,false);
let t61=SdfN("56",8,false);
let t62=SdfN("57",8,false);
let t63=SdfN("97",8,false);
let t64=SdfN("98",8,false);
let t65=SdfN("99",8,false);
let t66=SdfN("100",8,false);
let t67=SdfN("101",8,false);
let t68=SdfN("102",8,false);
let t69=SdfBytes([t53,t54,t55,t56,t57,t58,t59,t60,t61,t62,t63,t64,t65,t66,t67,t68]);
let t70=v128;
let t71=SdfConvert(t70,64,false);
let t72=SdfN("16",64,false);
let t73=SdfOp("CheckedDivide", [t71,t72]);
let t74=SdfN("1",64,false);
let t75=SdfSlice(t69,t73,t74);
let t76=SdfConcatBytes(t52,t75);
let t77=SdfN("48",8,false);
let t78=SdfN("49",8,false);
let t79=SdfN("50",8,false);
let t80=SdfN("51",8,false);
let t81=SdfN("52",8,false);
let t82=SdfN("53",8,false);
let t83=SdfN("54",8,false);
let t84=SdfN("55",8,false);
let t85=SdfN("56",8,false);
let t86=SdfN("57",8,false);
let t87=SdfN("97",8,false);
let t88=SdfN("98",8,false);
let t89=SdfN("99",8,false);
let t90=SdfN("100",8,false);
let t91=SdfN("101",8,false);
let t92=SdfN("102",8,false);
let t93=SdfBytes([t77,t78,t79,t80,t81,t82,t83,t84,t85,t86,t87,t88,t89,t90,t91,t92]);
let t94=v128;
let t95=SdfConvert(t94,64,false);
let t96=SdfN("16",64,false);
let t97=SdfOp("CheckedRemainder", [t95,t96]);
let t98=SdfN("1",64,false);
let t99=SdfSlice(t93,t97,t98);
let t100=SdfConcatBytes(t76,t99);
return t100;
});}
return SdfScope((t101:SdfFrame)=>{
let t102=v128;
let t103=SdfBytes([t102]);
return t103;
});
}));
return t104;
});
}));
return t105;
});
}));
return SdfConcatBytes(t24,t106);
}));
v125=t107;
let t108=v126;
let t109=SdfN("1",64,false);
let t110=SdfOp("CheckedAdd", [t108,t109]);
v126=t110;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
let t111=v125;
let t112=SdfN("34",8,false);
let t113=SdfBytes([t112]);
let t114=SdfConcatBytes(t111,t113);
let t115=SdfPack("ok", [t114]);
return t115;
}));
});
});}
function SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_75(v135:SdfValue,v136:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v135=SdfKeep(entry,v135);
v136=SdfKeep(entry,v136);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v135;
let t2=v136;
let t3=SdfPack("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", [t1,t2]);
return t3;
}));
});
});}
function SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(v138:SdfValue,v139:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v138=SdfKeep(entry,v138);
v139=SdfKeep(entry,v139);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t12=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t2=v138;
let t3=SdfGet(t2,3);
let t4=SdfPack("none",[]);
let t5=SdfOp("Equal", [t3,t4]);
if(SdfTest(t5)){return SdfScope((t6:SdfFrame)=>{
let t7=v138;
let t8=SdfPack("none",[]);
let t9=SdfPack("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", [t7,t8]);
let t10=SdfPack("ok", [t9]);
SdfExit("return",0,t10);
return SdfUnit();
});}
return SdfScope((t11:SdfFrame)=>{
return SdfUnit();
});
}));
SdfDrop(t12);
let t13=v139;
SdfEach(t13,141,(t14:SdfValue)=>{
return SdfScope((t15:SdfFrame)=>{
let v140=SdfKeep(t15,SdfMove(t14));
let t133=SdfKeep(t15,SdfScope((t16:SdfFrame)=>{
let t17=v140;
let t18=SdfGet(t17,0);
let t19=v138;
let t20=SdfGet(t19,0);
let t21=SdfOp("Equal", [t18,t20]);
if(SdfTest(t21)){return SdfScope((t22:SdfFrame)=>{
let t23=v140;
let t24=SdfGet(t23,1);
let v142=SdfKeep(t22,SdfMove(t24));
let t39=SdfKeep(t22,SdfScope((t25:SdfFrame)=>{
let t26=v138;
let t27=SdfGet(t26,0);
let t28=v142;
let t29=v138;
let t30=SdfGet(t29,1);
let t31=v138;
let t32=SdfGet(t31,2);
let t33=SdfDepprovenance.SdfFF1_51_E3_16_sdf_2eprovenance9_0_2e2_2e015_text_5flocation(t27,t28,t30,t32);
if(SdfTag(t33)=="ok"){return SdfScope((t34:SdfFrame)=>{
let v150=SdfKeep(t34,SdfMove(SdfGet(t33,0)));
let t35=v150;
return t35;
});}
if(SdfTag(t33)=="err"){return SdfScope((t36:SdfFrame)=>{
let v151=SdfKeep(t36,SdfMove(SdfGet(t33,0)));
let t37=v151;
let t38=SdfPack("err", [t37]);
SdfExit("return",0,t38);
return SdfUnit();
});}
return SdfFail();
}));
let v143=SdfKeep(t22,SdfMove(t39));
let t50=SdfKeep(t22,SdfScope((t40:SdfFrame)=>{
let t41=v143;
let t42=SdfGet(t41,4);
let t43=v138;
let t44=SdfGet(t43,4);
let t45=SdfOp("NotEqual", [t42,t44]);
if(SdfTest(t45)){return SdfScope((t46:SdfFrame)=>{
let t47=SdfText("source-snapshot-mismatch");
let t48=SdfPack("err", [t47]);
SdfExit("return",0,t48);
return SdfUnit();
});}
return SdfScope((t49:SdfFrame)=>{
return SdfUnit();
});
}));
SdfDrop(t50);
let t51=SdfN("0",64,false);
let v145=SdfKeep(t22,SdfMove(t51));
let t52=v138;
let t53=SdfGet(t52,1);
let v146=SdfKeep(t22,SdfMove(t53));
let t54=SdfN("0",64,false);
let v149=t54;
SdfLoop("counted",147,()=>{
return SdfScope((t55:SdfFrame)=>{
let t56=v149;
let t57=v138;
let t58=SdfGet(t57,1);
let t59=SdfOp("Less", [t56,t58]);
return t59;
});
},()=>{
return SdfScope((t60:SdfFrame)=>{
let t72=SdfKeep(t60,SdfScope((t61:SdfFrame)=>{
let t62=v142;
let t63=v149;
let t64=SdfRead(t62,t63);
let t65=SdfN("10",8,false);
let t66=SdfOp("Equal", [t64,t65]);
if(SdfTest(t66)){return SdfScope((t67:SdfFrame)=>{
let t68=v149;
let t69=SdfN("1",64,false);
let t70=SdfOp("CheckedAdd", [t68,t69]);
v145=t70;
return SdfUnit();
});}
return SdfScope((t71:SdfFrame)=>{
return SdfUnit();
});
}));
SdfDrop(t72);
return SdfUnit();
});
},()=>{
v149=SdfOp("CheckedAdd",[v149,SdfN("1",64,false)]);return SdfUnit();
});
SdfLoop("while",148,()=>{
return SdfScope((t73:SdfFrame)=>{
let t84=SdfKeep(t73,SdfScope((t74:SdfFrame)=>{
let t75=v146;
let t76=v142;
let t77=SdfBufferLen(t76);
let t78=SdfOp("Less", [t75,t77]);
if(!SdfTest(t78)){return t78;}
let t79=v142;
let t80=v146;
let t81=SdfRead(t79,t80);
let t82=SdfN("10",8,false);
let t83=SdfOp("NotEqual", [t81,t82]);
return t83;
}));
return t84;
});
},()=>{
return SdfScope((t85:SdfFrame)=>{
let t86=v146;
let t87=SdfN("1",64,false);
let t88=SdfOp("CheckedAdd", [t86,t87]);
v146=t88;
return SdfUnit();
});
},()=>{
return SdfUnit();
});
let t113=SdfKeep(t22,SdfScope((t89:SdfFrame)=>{
let t107=SdfKeep(t89,SdfScope((t90:SdfFrame)=>{
let t91=v146;
let t92=v142;
let t93=SdfBufferLen(t92);
let t94=SdfOp("Less", [t91,t93]);
if(!SdfTest(t94)){return t94;}
let t106=SdfKeep(t90,SdfScope((t95:SdfFrame)=>{
let t96=v146;
let t97=v145;
let t98=SdfOp("Greater", [t96,t97]);
if(!SdfTest(t98)){return t98;}
let t99=v142;
let t100=v146;
let t101=SdfN("1",64,false);
let t102=SdfOp("CheckedSubtract", [t100,t101]);
let t103=SdfRead(t99,t102);
let t104=SdfN("13",8,false);
let t105=SdfOp("Equal", [t103,t104]);
return t105;
}));
return t106;
}));
if(SdfTest(t107)){return SdfScope((t108:SdfFrame)=>{
let t109=v146;
let t110=SdfN("1",64,false);
let t111=SdfOp("CheckedSubtract", [t109,t110]);
v146=t111;
return SdfUnit();
});}
return SdfScope((t112:SdfFrame)=>{
return SdfUnit();
});
}));
SdfDrop(t113);
let t126=SdfKeep(t22,SdfScope((t114:SdfFrame)=>{
let t115=v138;
let t116=SdfGet(t115,0);
let t117=v142;
let t118=v145;
let t119=v146;
let t120=SdfDepprovenance.SdfFF1_51_E3_16_sdf_2eprovenance9_0_2e2_2e015_text_5flocation(t116,t117,t118,t119);
if(SdfTag(t120)=="ok"){return SdfScope((t121:SdfFrame)=>{
let v152=SdfKeep(t121,SdfMove(SdfGet(t120,0)));
let t122=v152;
return t122;
});}
if(SdfTag(t120)=="err"){return SdfScope((t123:SdfFrame)=>{
let v153=SdfKeep(t123,SdfMove(SdfGet(t120,0)));
let t124=v153;
let t125=SdfPack("err", [t124]);
SdfExit("return",0,t125);
return SdfUnit();
});}
return SdfFail();
}));
let v144=SdfKeep(t22,SdfMove(t126));
let t127=v143;
let t128=v144;
let t129=SdfPack("some", [t128]);
let t130=SdfPack("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", [t127,t129]);
let t131=SdfPack("ok", [t130]);
SdfExit("return",0,t131);
return SdfUnit();
});}
return SdfScope((t132:SdfFrame)=>{
return SdfUnit();
});
}));
SdfDrop(t133);
return SdfUnit();
});
});
let t134=v138;
let t135=SdfPack("none",[]);
let t136=SdfPack("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", [t134,t135]);
let t137=SdfPack("ok", [t136]);
return t137;
}));
});
});}
function SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(v155:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v155=SdfKeep(entry,v155);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t85=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t84=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t81=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t70=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t59=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t56=SdfKeep(t5,SdfScope((t6:SdfFrame)=>{
let t45=SdfKeep(t6,SdfScope((t7:SdfFrame)=>{
let t36=SdfKeep(t7,SdfScope((t8:SdfFrame)=>{
let t33=SdfKeep(t8,SdfScope((t9:SdfFrame)=>{
let t10=SdfN("123",8,false);
let t11=SdfBytes([t10]);
let t12=SdfN("34",8,false);
let t13=SdfN("111",8,false);
let t14=SdfN("102",8,false);
let t15=SdfN("102",8,false);
let t16=SdfN("115",8,false);
let t17=SdfN("101",8,false);
let t18=SdfN("116",8,false);
let t19=SdfN("34",8,false);
let t20=SdfN("58",8,false);
let t21=SdfBytes([t12,t13,t14,t15,t16,t17,t18,t19,t20]);
let t22=SdfConcatBytes(t11,t21);
let t32=SdfKeep(t9,SdfScope((t23:SdfFrame)=>{
let t24=v155;
let t25=SdfGet(t24,0);
let t26=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t25);
if(SdfTag(t26)=="ok"){return SdfScope((t27:SdfFrame)=>{
let v156=SdfKeep(t27,SdfMove(SdfGet(t26,0)));
let t28=v156;
return t28;
});}
if(SdfTag(t26)=="err"){return SdfScope((t29:SdfFrame)=>{
let v157=SdfKeep(t29,SdfMove(SdfGet(t26,0)));
let t30=v157;
let t31=SdfPack("err", [t30]);
SdfExit("return",0,t31);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t22,t32);
}));
let t34=SdfN("44",8,false);
let t35=SdfBytes([t34]);
return SdfConcatBytes(t33,t35);
}));
let t37=SdfN("34",8,false);
let t38=SdfN("108",8,false);
let t39=SdfN("105",8,false);
let t40=SdfN("110",8,false);
let t41=SdfN("101",8,false);
let t42=SdfN("34",8,false);
let t43=SdfN("58",8,false);
let t44=SdfBytes([t37,t38,t39,t40,t41,t42,t43]);
return SdfConcatBytes(t36,t44);
}));
let t55=SdfKeep(t6,SdfScope((t46:SdfFrame)=>{
let t47=v155;
let t48=SdfGet(t47,1);
let t49=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t48);
if(SdfTag(t49)=="ok"){return SdfScope((t50:SdfFrame)=>{
let v158=SdfKeep(t50,SdfMove(SdfGet(t49,0)));
let t51=v158;
return t51;
});}
if(SdfTag(t49)=="err"){return SdfScope((t52:SdfFrame)=>{
let v159=SdfKeep(t52,SdfMove(SdfGet(t49,0)));
let t53=v159;
let t54=SdfPack("err", [t53]);
SdfExit("return",0,t54);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t45,t55);
}));
let t57=SdfN("44",8,false);
let t58=SdfBytes([t57]);
return SdfConcatBytes(t56,t58);
}));
let t60=SdfN("34",8,false);
let t61=SdfN("99",8,false);
let t62=SdfN("111",8,false);
let t63=SdfN("108",8,false);
let t64=SdfN("117",8,false);
let t65=SdfN("109",8,false);
let t66=SdfN("110",8,false);
let t67=SdfN("34",8,false);
let t68=SdfN("58",8,false);
let t69=SdfBytes([t60,t61,t62,t63,t64,t65,t66,t67,t68]);
return SdfConcatBytes(t59,t69);
}));
let t80=SdfKeep(t3,SdfScope((t71:SdfFrame)=>{
let t72=v155;
let t73=SdfGet(t72,2);
let t74=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t73);
if(SdfTag(t74)=="ok"){return SdfScope((t75:SdfFrame)=>{
let v160=SdfKeep(t75,SdfMove(SdfGet(t74,0)));
let t76=v160;
return t76;
});}
if(SdfTag(t74)=="err"){return SdfScope((t77:SdfFrame)=>{
let v161=SdfKeep(t77,SdfMove(SdfGet(t74,0)));
let t78=v161;
let t79=SdfPack("err", [t78]);
SdfExit("return",0,t79);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t70,t80);
}));
let t82=SdfN("125",8,false);
let t83=SdfBytes([t82]);
return SdfConcatBytes(t81,t83);
}));
return SdfPack("ok", [t84]);
}));
return t85;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(v163:SdfValue,v164:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v163=SdfKeep(entry,v163);
v164=SdfKeep(entry,v164);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t10=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t2=v163;
let t3=v164;
let t4=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(t2,t3);
if(SdfTag(t4)=="ok"){return SdfScope((t5:SdfFrame)=>{
let v166=SdfKeep(t5,SdfMove(SdfGet(t4,0)));
let t6=v166;
return t6;
});}
if(SdfTag(t4)=="err"){return SdfScope((t7:SdfFrame)=>{
let v167=SdfKeep(t7,SdfMove(SdfGet(t4,0)));
let t8=v167;
let t9=SdfPack("err", [t8]);
SdfExit("return",0,t9);
return SdfUnit();
});}
return SdfFail();
}));
let v165=SdfKeep(t0,SdfMove(t10));
let t231=SdfKeep(t0,SdfScope((t11:SdfFrame)=>{
let t230=SdfKeep(t11,SdfScope((t12:SdfFrame)=>{
let t227=SdfKeep(t12,SdfScope((t13:SdfFrame)=>{
let t195=SdfKeep(t13,SdfScope((t14:SdfFrame)=>{
let t179=SdfKeep(t14,SdfScope((t15:SdfFrame)=>{
let t176=SdfKeep(t15,SdfScope((t16:SdfFrame)=>{
let t110=SdfKeep(t16,SdfScope((t17:SdfFrame)=>{
let t101=SdfKeep(t17,SdfScope((t18:SdfFrame)=>{
let t98=SdfKeep(t18,SdfScope((t19:SdfFrame)=>{
let t86=SdfKeep(t19,SdfScope((t20:SdfFrame)=>{
let t78=SdfKeep(t20,SdfScope((t21:SdfFrame)=>{
let t75=SdfKeep(t21,SdfScope((t22:SdfFrame)=>{
let t63=SdfKeep(t22,SdfScope((t23:SdfFrame)=>{
let t53=SdfKeep(t23,SdfScope((t24:SdfFrame)=>{
let t50=SdfKeep(t24,SdfScope((t25:SdfFrame)=>{
let t26=SdfN("123",8,false);
let t27=SdfBytes([t26]);
let t28=SdfN("34",8,false);
let t29=SdfN("115",8,false);
let t30=SdfN("111",8,false);
let t31=SdfN("117",8,false);
let t32=SdfN("114",8,false);
let t33=SdfN("99",8,false);
let t34=SdfN("101",8,false);
let t35=SdfN("34",8,false);
let t36=SdfN("58",8,false);
let t37=SdfBytes([t28,t29,t30,t31,t32,t33,t34,t35,t36]);
let t38=SdfConcatBytes(t27,t37);
let t49=SdfKeep(t25,SdfScope((t39:SdfFrame)=>{
let t40=v165;
let t41=SdfGet(t40,0);
let t42=SdfGet(t41,0);
let t43=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t42);
if(SdfTag(t43)=="ok"){return SdfScope((t44:SdfFrame)=>{
let v168=SdfKeep(t44,SdfMove(SdfGet(t43,0)));
let t45=v168;
return t45;
});}
if(SdfTag(t43)=="err"){return SdfScope((t46:SdfFrame)=>{
let v169=SdfKeep(t46,SdfMove(SdfGet(t43,0)));
let t47=v169;
let t48=SdfPack("err", [t47]);
SdfExit("return",0,t48);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t38,t49);
}));
let t51=SdfN("44",8,false);
let t52=SdfBytes([t51]);
return SdfConcatBytes(t50,t52);
}));
let t54=SdfN("34",8,false);
let t55=SdfN("115",8,false);
let t56=SdfN("116",8,false);
let t57=SdfN("97",8,false);
let t58=SdfN("114",8,false);
let t59=SdfN("116",8,false);
let t60=SdfN("34",8,false);
let t61=SdfN("58",8,false);
let t62=SdfBytes([t54,t55,t56,t57,t58,t59,t60,t61]);
return SdfConcatBytes(t53,t62);
}));
let t74=SdfKeep(t22,SdfScope((t64:SdfFrame)=>{
let t65=v165;
let t66=SdfGet(t65,0);
let t67=SdfGet(t66,1);
let t68=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t67);
if(SdfTag(t68)=="ok"){return SdfScope((t69:SdfFrame)=>{
let v170=SdfKeep(t69,SdfMove(SdfGet(t68,0)));
let t70=v170;
return t70;
});}
if(SdfTag(t68)=="err"){return SdfScope((t71:SdfFrame)=>{
let v171=SdfKeep(t71,SdfMove(SdfGet(t68,0)));
let t72=v171;
let t73=SdfPack("err", [t72]);
SdfExit("return",0,t73);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t63,t74);
}));
let t76=SdfN("44",8,false);
let t77=SdfBytes([t76]);
return SdfConcatBytes(t75,t77);
}));
let t79=SdfN("34",8,false);
let t80=SdfN("101",8,false);
let t81=SdfN("110",8,false);
let t82=SdfN("100",8,false);
let t83=SdfN("34",8,false);
let t84=SdfN("58",8,false);
let t85=SdfBytes([t79,t80,t81,t82,t83,t84]);
return SdfConcatBytes(t78,t85);
}));
let t97=SdfKeep(t19,SdfScope((t87:SdfFrame)=>{
let t88=v165;
let t89=SdfGet(t88,0);
let t90=SdfGet(t89,2);
let t91=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t90);
if(SdfTag(t91)=="ok"){return SdfScope((t92:SdfFrame)=>{
let v172=SdfKeep(t92,SdfMove(SdfGet(t91,0)));
let t93=v172;
return t93;
});}
if(SdfTag(t91)=="err"){return SdfScope((t94:SdfFrame)=>{
let v173=SdfKeep(t94,SdfMove(SdfGet(t91,0)));
let t95=v173;
let t96=SdfPack("err", [t95]);
SdfExit("return",0,t96);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t86,t97);
}));
let t99=SdfN("44",8,false);
let t100=SdfBytes([t99]);
return SdfConcatBytes(t98,t100);
}));
let t102=SdfN("34",8,false);
let t103=SdfN("116",8,false);
let t104=SdfN("101",8,false);
let t105=SdfN("120",8,false);
let t106=SdfN("116",8,false);
let t107=SdfN("34",8,false);
let t108=SdfN("58",8,false);
let t109=SdfBytes([t102,t103,t104,t105,t106,t107,t108]);
return SdfConcatBytes(t101,t109);
}));
let t175=SdfKeep(t16,SdfScope((t111:SdfFrame)=>{
let t112=v165;
let t113=SdfGet(t112,0);
let t114=SdfGet(t113,3);
if(SdfTag(t114)=="some"){return SdfScope((t115:SdfFrame)=>{
let v174=SdfKeep(t115,SdfMove(SdfGet(t114,0)));
let t168=SdfKeep(t115,SdfScope((t116:SdfFrame)=>{
let t165=SdfKeep(t116,SdfScope((t117:SdfFrame)=>{
let t154=SdfKeep(t117,SdfScope((t118:SdfFrame)=>{
let t146=SdfKeep(t118,SdfScope((t119:SdfFrame)=>{
let t143=SdfKeep(t119,SdfScope((t120:SdfFrame)=>{
let t121=SdfN("123",8,false);
let t122=SdfBytes([t121]);
let t123=SdfN("34",8,false);
let t124=SdfN("115",8,false);
let t125=SdfN("116",8,false);
let t126=SdfN("97",8,false);
let t127=SdfN("114",8,false);
let t128=SdfN("116",8,false);
let t129=SdfN("34",8,false);
let t130=SdfN("58",8,false);
let t131=SdfBytes([t123,t124,t125,t126,t127,t128,t129,t130]);
let t132=SdfConcatBytes(t122,t131);
let t142=SdfKeep(t120,SdfScope((t133:SdfFrame)=>{
let t134=v174;
let t135=SdfGet(t134,0);
let t136=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(t135);
if(SdfTag(t136)=="ok"){return SdfScope((t137:SdfFrame)=>{
let v175=SdfKeep(t137,SdfMove(SdfGet(t136,0)));
let t138=v175;
return t138;
});}
if(SdfTag(t136)=="err"){return SdfScope((t139:SdfFrame)=>{
let v176=SdfKeep(t139,SdfMove(SdfGet(t136,0)));
let t140=v176;
let t141=SdfPack("err", [t140]);
SdfExit("return",0,t141);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t132,t142);
}));
let t144=SdfN("44",8,false);
let t145=SdfBytes([t144]);
return SdfConcatBytes(t143,t145);
}));
let t147=SdfN("34",8,false);
let t148=SdfN("101",8,false);
let t149=SdfN("110",8,false);
let t150=SdfN("100",8,false);
let t151=SdfN("34",8,false);
let t152=SdfN("58",8,false);
let t153=SdfBytes([t147,t148,t149,t150,t151,t152]);
return SdfConcatBytes(t146,t153);
}));
let t164=SdfKeep(t117,SdfScope((t155:SdfFrame)=>{
let t156=v174;
let t157=SdfGet(t156,1);
let t158=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(t157);
if(SdfTag(t158)=="ok"){return SdfScope((t159:SdfFrame)=>{
let v177=SdfKeep(t159,SdfMove(SdfGet(t158,0)));
let t160=v177;
return t160;
});}
if(SdfTag(t158)=="err"){return SdfScope((t161:SdfFrame)=>{
let v178=SdfKeep(t161,SdfMove(SdfGet(t158,0)));
let t162=v178;
let t163=SdfPack("err", [t162]);
SdfExit("return",0,t163);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t154,t164);
}));
let t166=SdfN("125",8,false);
let t167=SdfBytes([t166]);
return SdfConcatBytes(t165,t167);
}));
return t168;
});}
if(SdfTag(t114)=="none"){return SdfScope((t169:SdfFrame)=>{
let t170=SdfN("110",8,false);
let t171=SdfN("117",8,false);
let t172=SdfN("108",8,false);
let t173=SdfN("108",8,false);
let t174=SdfBytes([t170,t171,t172,t173]);
return t174;
});}
return SdfFail();
}));
return SdfConcatBytes(t110,t175);
}));
let t177=SdfN("44",8,false);
let t178=SdfBytes([t177]);
return SdfConcatBytes(t176,t178);
}));
let t180=SdfN("34",8,false);
let t181=SdfN("115",8,false);
let t182=SdfN("111",8,false);
let t183=SdfN("117",8,false);
let t184=SdfN("114",8,false);
let t185=SdfN("99",8,false);
let t186=SdfN("101",8,false);
let t187=SdfN("95",8,false);
let t188=SdfN("108",8,false);
let t189=SdfN("105",8,false);
let t190=SdfN("110",8,false);
let t191=SdfN("101",8,false);
let t192=SdfN("34",8,false);
let t193=SdfN("58",8,false);
let t194=SdfBytes([t180,t181,t182,t183,t184,t185,t186,t187,t188,t189,t190,t191,t192,t193]);
return SdfConcatBytes(t179,t194);
}));
let t226=SdfKeep(t13,SdfScope((t196:SdfFrame)=>{
let t197=v165;
let t198=SdfGet(t197,1);
if(SdfTag(t198)=="some"){return SdfScope((t199:SdfFrame)=>{
let v179=SdfKeep(t199,SdfMove(SdfGet(t198,0)));
let t219=SdfKeep(t199,SdfScope((t200:SdfFrame)=>{
let t213=SdfKeep(t200,SdfScope((t201:SdfFrame)=>{
let t212=SdfKeep(t201,SdfScope((t202:SdfFrame)=>{
let t203=v179;
let t204=SdfGet(t203,4);
let t205=SdfN("18446744073709551615",64,false);
let t206=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t204,t205);
if(SdfTag(t206)=="ok"){return SdfScope((t207:SdfFrame)=>{
let v180=SdfKeep(t207,SdfMove(SdfGet(t206,0)));
let t208=v180;
return t208;
});}
if(SdfTag(t206)=="err"){return SdfScope((t209:SdfFrame)=>{
let v181=SdfKeep(t209,SdfMove(SdfGet(t206,0)));
let t210=SdfText("invalid-text");
let t211=SdfPack("err", [t210]);
SdfExit("return",0,t211);
return SdfUnit();
});}
return SdfFail();
}));
return SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t212);
}));
if(SdfTag(t213)=="ok"){return SdfScope((t214:SdfFrame)=>{
let v182=SdfKeep(t214,SdfMove(SdfGet(t213,0)));
let t215=v182;
return t215;
});}
if(SdfTag(t213)=="err"){return SdfScope((t216:SdfFrame)=>{
let v183=SdfKeep(t216,SdfMove(SdfGet(t213,0)));
let t217=v183;
let t218=SdfPack("err", [t217]);
SdfExit("return",0,t218);
return SdfUnit();
});}
return SdfFail();
}));
return t219;
});}
if(SdfTag(t198)=="none"){return SdfScope((t220:SdfFrame)=>{
let t221=SdfN("110",8,false);
let t222=SdfN("117",8,false);
let t223=SdfN("108",8,false);
let t224=SdfN("108",8,false);
let t225=SdfBytes([t221,t222,t223,t224]);
return t225;
});}
return SdfFail();
}));
return SdfConcatBytes(t195,t226);
}));
let t228=SdfN("125",8,false);
let t229=SdfBytes([t228]);
return SdfConcatBytes(t227,t229);
}));
return SdfPack("ok", [t230]);
}));
return t231;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125(v185:SdfValue,v186:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v185=SdfKeep(entry,v185);
v186=SdfKeep(entry,v186);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t56=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t55=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t52=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t41=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t31=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t28=SdfKeep(t5,SdfScope((t6:SdfFrame)=>{
let t7=SdfN("123",8,false);
let t8=SdfBytes([t7]);
let t9=SdfN("34",8,false);
let t10=SdfN("110",8,false);
let t11=SdfN("97",8,false);
let t12=SdfN("109",8,false);
let t13=SdfN("101",8,false);
let t14=SdfN("34",8,false);
let t15=SdfN("58",8,false);
let t16=SdfBytes([t9,t10,t11,t12,t13,t14,t15]);
let t17=SdfConcatBytes(t8,t16);
let t27=SdfKeep(t6,SdfScope((t18:SdfFrame)=>{
let t19=v185;
let t20=SdfGet(t19,0);
let t21=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t20);
if(SdfTag(t21)=="ok"){return SdfScope((t22:SdfFrame)=>{
let v187=SdfKeep(t22,SdfMove(SdfGet(t21,0)));
let t23=v187;
return t23;
});}
if(SdfTag(t21)=="err"){return SdfScope((t24:SdfFrame)=>{
let v188=SdfKeep(t24,SdfMove(SdfGet(t21,0)));
let t25=v188;
let t26=SdfPack("err", [t25]);
SdfExit("return",0,t26);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t17,t27);
}));
let t29=SdfN("44",8,false);
let t30=SdfBytes([t29]);
return SdfConcatBytes(t28,t30);
}));
let t32=SdfN("34",8,false);
let t33=SdfN("118",8,false);
let t34=SdfN("97",8,false);
let t35=SdfN("108",8,false);
let t36=SdfN("117",8,false);
let t37=SdfN("101",8,false);
let t38=SdfN("34",8,false);
let t39=SdfN("58",8,false);
let t40=SdfBytes([t32,t33,t34,t35,t36,t37,t38,t39]);
return SdfConcatBytes(t31,t40);
}));
let t51=SdfKeep(t3,SdfScope((t42:SdfFrame)=>{
let t43=v185;
let t44=SdfGet(t43,1);
let t45=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t44);
if(SdfTag(t45)=="ok"){return SdfScope((t46:SdfFrame)=>{
let v189=SdfKeep(t46,SdfMove(SdfGet(t45,0)));
let t47=v189;
return t47;
});}
if(SdfTag(t45)=="err"){return SdfScope((t48:SdfFrame)=>{
let v190=SdfKeep(t48,SdfMove(SdfGet(t45,0)));
let t49=v190;
let t50=SdfPack("err", [t49]);
SdfExit("return",0,t50);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t41,t51);
}));
let t53=SdfN("125",8,false);
let t54=SdfBytes([t53]);
return SdfConcatBytes(t52,t54);
}));
return SdfPack("ok", [t55]);
}));
return t56;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(v192:SdfValue,v193:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v192=SdfKeep(entry,v192);
v193=SdfKeep(entry,v193);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t127=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t126=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t123=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t84=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t70=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t67=SdfKeep(t5,SdfScope((t6:SdfFrame)=>{
let t46=SdfKeep(t6,SdfScope((t7:SdfFrame)=>{
let t38=SdfKeep(t7,SdfScope((t8:SdfFrame)=>{
let t35=SdfKeep(t8,SdfScope((t9:SdfFrame)=>{
let t10=SdfN("123",8,false);
let t11=SdfBytes([t10]);
let t12=SdfN("34",8,false);
let t13=SdfN("102",8,false);
let t14=SdfN("97",8,false);
let t15=SdfN("108",8,false);
let t16=SdfN("108",8,false);
let t17=SdfN("98",8,false);
let t18=SdfN("97",8,false);
let t19=SdfN("99",8,false);
let t20=SdfN("107",8,false);
let t21=SdfN("34",8,false);
let t22=SdfN("58",8,false);
let t23=SdfBytes([t12,t13,t14,t15,t16,t17,t18,t19,t20,t21,t22]);
let t24=SdfConcatBytes(t11,t23);
let t34=SdfKeep(t9,SdfScope((t25:SdfFrame)=>{
let t26=v192;
let t27=SdfGet(t26,0);
let t28=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t27);
if(SdfTag(t28)=="ok"){return SdfScope((t29:SdfFrame)=>{
let v194=SdfKeep(t29,SdfMove(SdfGet(t28,0)));
let t30=v194;
return t30;
});}
if(SdfTag(t28)=="err"){return SdfScope((t31:SdfFrame)=>{
let v195=SdfKeep(t31,SdfMove(SdfGet(t28,0)));
let t32=v195;
let t33=SdfPack("err", [t32]);
SdfExit("return",0,t33);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t24,t34);
}));
let t36=SdfN("44",8,false);
let t37=SdfBytes([t36]);
return SdfConcatBytes(t35,t37);
}));
let t39=SdfN("34",8,false);
let t40=SdfN("107",8,false);
let t41=SdfN("101",8,false);
let t42=SdfN("121",8,false);
let t43=SdfN("34",8,false);
let t44=SdfN("58",8,false);
let t45=SdfBytes([t39,t40,t41,t42,t43,t44]);
return SdfConcatBytes(t38,t45);
}));
let t66=SdfKeep(t6,SdfScope((t47:SdfFrame)=>{
let t48=v192;
let t49=SdfGet(t48,1);
if(SdfTag(t49)=="some"){return SdfScope((t50:SdfFrame)=>{
let v196=SdfKeep(t50,SdfMove(SdfGet(t49,0)));
let t59=SdfKeep(t50,SdfScope((t51:SdfFrame)=>{
let t52=v196;
let t53=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t52);
if(SdfTag(t53)=="ok"){return SdfScope((t54:SdfFrame)=>{
let v197=SdfKeep(t54,SdfMove(SdfGet(t53,0)));
let t55=v197;
return t55;
});}
if(SdfTag(t53)=="err"){return SdfScope((t56:SdfFrame)=>{
let v198=SdfKeep(t56,SdfMove(SdfGet(t53,0)));
let t57=v198;
let t58=SdfPack("err", [t57]);
SdfExit("return",0,t58);
return SdfUnit();
});}
return SdfFail();
}));
return t59;
});}
if(SdfTag(t49)=="none"){return SdfScope((t60:SdfFrame)=>{
let t61=SdfN("110",8,false);
let t62=SdfN("117",8,false);
let t63=SdfN("108",8,false);
let t64=SdfN("108",8,false);
let t65=SdfBytes([t61,t62,t63,t64]);
return t65;
});}
return SdfFail();
}));
return SdfConcatBytes(t46,t66);
}));
let t68=SdfN("44",8,false);
let t69=SdfBytes([t68]);
return SdfConcatBytes(t67,t69);
}));
let t71=SdfN("34",8,false);
let t72=SdfN("97",8,false);
let t73=SdfN("114",8,false);
let t74=SdfN("103",8,false);
let t75=SdfN("117",8,false);
let t76=SdfN("109",8,false);
let t77=SdfN("101",8,false);
let t78=SdfN("110",8,false);
let t79=SdfN("116",8,false);
let t80=SdfN("115",8,false);
let t81=SdfN("34",8,false);
let t82=SdfN("58",8,false);
let t83=SdfBytes([t71,t72,t73,t74,t75,t76,t77,t78,t79,t80,t81,t82]);
return SdfConcatBytes(t70,t83);
}));
let t122=SdfKeep(t3,SdfScope((t85:SdfFrame)=>{
return SdfScope((t86:SdfFrame)=>{
let t87=SdfN("91",8,false);
let t88=SdfBytes([t87]);
let v199=SdfKeep(t86,SdfMove(t88));
let t89=SdfBool(true);
let v202=SdfKeep(t86,SdfMove(t89));
let t90=v192;
let t91=SdfGet(t90,2);
SdfEach(t91,201,(t92:SdfValue)=>{
return SdfScope((t93:SdfFrame)=>{
let v200=SdfKeep(t93,SdfMove(t92));
let t116=SdfKeep(t93,SdfScope((t94:SdfFrame)=>{
let t105=SdfKeep(t94,SdfScope((t95:SdfFrame)=>{
let t96=v199;
let t104=SdfKeep(t95,SdfScope((t97:SdfFrame)=>{
let t98=v202;
if(SdfTest(t98)){return SdfScope((t99:SdfFrame)=>{
let t100=SdfBytes([]);
return t100;
});}
return SdfScope((t101:SdfFrame)=>{
let t102=SdfN("44",8,false);
let t103=SdfBytes([t102]);
return t103;
});
}));
return SdfConcatBytes(t96,t104);
}));
let t115=SdfKeep(t94,SdfScope((t106:SdfFrame)=>{
let t107=v200;
let t108=v193;
let t109=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125(t107,t108);
if(SdfTag(t109)=="ok"){return SdfScope((t110:SdfFrame)=>{
let v203=SdfKeep(t110,SdfMove(SdfGet(t109,0)));
let t111=v203;
return t111;
});}
if(SdfTag(t109)=="err"){return SdfScope((t112:SdfFrame)=>{
let v204=SdfKeep(t112,SdfMove(SdfGet(t109,0)));
let t113=v204;
let t114=SdfPack("err", [t113]);
SdfExit("return",0,t114);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t105,t115);
}));
v199=t116;
let t117=SdfBool(false);
v202=t117;
return SdfUnit();
});
});
let t118=v199;
let t119=SdfN("93",8,false);
let t120=SdfBytes([t119]);
let t121=SdfConcatBytes(t118,t120);
return t121;
});
}));
return SdfConcatBytes(t84,t122);
}));
let t124=SdfN("125",8,false);
let t125=SdfBytes([t124]);
return SdfConcatBytes(t123,t125);
}));
return SdfPack("ok", [t126]);
}));
return t127;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146(v206:SdfValue,v207:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v206=SdfKeep(entry,v206);
v207=SdfKeep(entry,v207);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t74=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t73=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t70=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t48=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t36=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t33=SdfKeep(t5,SdfScope((t6:SdfFrame)=>{
let t7=SdfN("123",8,false);
let t8=SdfBytes([t7]);
let t9=SdfN("34",8,false);
let t10=SdfN("108",8,false);
let t11=SdfN("111",8,false);
let t12=SdfN("99",8,false);
let t13=SdfN("97",8,false);
let t14=SdfN("116",8,false);
let t15=SdfN("105",8,false);
let t16=SdfN("111",8,false);
let t17=SdfN("110",8,false);
let t18=SdfN("34",8,false);
let t19=SdfN("58",8,false);
let t20=SdfBytes([t9,t10,t11,t12,t13,t14,t15,t16,t17,t18,t19]);
let t21=SdfConcatBytes(t8,t20);
let t32=SdfKeep(t6,SdfScope((t22:SdfFrame)=>{
let t23=v206;
let t24=SdfGet(t23,0);
let t25=v207;
let t26=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(t24,t25);
if(SdfTag(t26)=="ok"){return SdfScope((t27:SdfFrame)=>{
let v208=SdfKeep(t27,SdfMove(SdfGet(t26,0)));
let t28=v208;
return t28;
});}
if(SdfTag(t26)=="err"){return SdfScope((t29:SdfFrame)=>{
let v209=SdfKeep(t29,SdfMove(SdfGet(t26,0)));
let t30=v209;
let t31=SdfPack("err", [t30]);
SdfExit("return",0,t31);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t21,t32);
}));
let t34=SdfN("44",8,false);
let t35=SdfBytes([t34]);
return SdfConcatBytes(t33,t35);
}));
let t37=SdfN("34",8,false);
let t38=SdfN("109",8,false);
let t39=SdfN("101",8,false);
let t40=SdfN("115",8,false);
let t41=SdfN("115",8,false);
let t42=SdfN("97",8,false);
let t43=SdfN("103",8,false);
let t44=SdfN("101",8,false);
let t45=SdfN("34",8,false);
let t46=SdfN("58",8,false);
let t47=SdfBytes([t37,t38,t39,t40,t41,t42,t43,t44,t45,t46]);
return SdfConcatBytes(t36,t47);
}));
let t69=SdfKeep(t3,SdfScope((t49:SdfFrame)=>{
let t50=v206;
let t51=SdfGet(t50,1);
if(SdfTag(t51)=="some"){return SdfScope((t52:SdfFrame)=>{
let v210=SdfKeep(t52,SdfMove(SdfGet(t51,0)));
let t62=SdfKeep(t52,SdfScope((t53:SdfFrame)=>{
let t54=v210;
let t55=v207;
let t56=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t54,t55);
if(SdfTag(t56)=="ok"){return SdfScope((t57:SdfFrame)=>{
let v211=SdfKeep(t57,SdfMove(SdfGet(t56,0)));
let t58=v211;
return t58;
});}
if(SdfTag(t56)=="err"){return SdfScope((t59:SdfFrame)=>{
let v212=SdfKeep(t59,SdfMove(SdfGet(t56,0)));
let t60=v212;
let t61=SdfPack("err", [t60]);
SdfExit("return",0,t61);
return SdfUnit();
});}
return SdfFail();
}));
return t62;
});}
if(SdfTag(t51)=="none"){return SdfScope((t63:SdfFrame)=>{
let t64=SdfN("110",8,false);
let t65=SdfN("117",8,false);
let t66=SdfN("108",8,false);
let t67=SdfN("108",8,false);
let t68=SdfBytes([t64,t65,t66,t67]);
return t68;
});}
return SdfFail();
}));
return SdfConcatBytes(t48,t69);
}));
let t71=SdfN("125",8,false);
let t72=SdfBytes([t71]);
return SdfConcatBytes(t70,t72);
}));
return SdfPack("ok", [t73]);
}));
return t74;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154(v214:SdfValue,v215:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v214=SdfKeep(entry,v214);
v215=SdfKeep(entry,v215);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t67=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t66=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t63=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t52=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t36=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t33=SdfKeep(t5,SdfScope((t6:SdfFrame)=>{
let t7=SdfN("123",8,false);
let t8=SdfBytes([t7]);
let t9=SdfN("34",8,false);
let t10=SdfN("108",8,false);
let t11=SdfN("111",8,false);
let t12=SdfN("99",8,false);
let t13=SdfN("97",8,false);
let t14=SdfN("116",8,false);
let t15=SdfN("105",8,false);
let t16=SdfN("111",8,false);
let t17=SdfN("110",8,false);
let t18=SdfN("34",8,false);
let t19=SdfN("58",8,false);
let t20=SdfBytes([t9,t10,t11,t12,t13,t14,t15,t16,t17,t18,t19]);
let t21=SdfConcatBytes(t8,t20);
let t32=SdfKeep(t6,SdfScope((t22:SdfFrame)=>{
let t23=v214;
let t24=SdfGet(t23,0);
let t25=v215;
let t26=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(t24,t25);
if(SdfTag(t26)=="ok"){return SdfScope((t27:SdfFrame)=>{
let v216=SdfKeep(t27,SdfMove(SdfGet(t26,0)));
let t28=v216;
return t28;
});}
if(SdfTag(t26)=="err"){return SdfScope((t29:SdfFrame)=>{
let v217=SdfKeep(t29,SdfMove(SdfGet(t26,0)));
let t30=v217;
let t31=SdfPack("err", [t30]);
SdfExit("return",0,t31);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t21,t32);
}));
let t34=SdfN("44",8,false);
let t35=SdfBytes([t34]);
return SdfConcatBytes(t33,t35);
}));
let t37=SdfN("34",8,false);
let t38=SdfN("114",8,false);
let t39=SdfN("101",8,false);
let t40=SdfN("112",8,false);
let t41=SdfN("108",8,false);
let t42=SdfN("97",8,false);
let t43=SdfN("99",8,false);
let t44=SdfN("101",8,false);
let t45=SdfN("109",8,false);
let t46=SdfN("101",8,false);
let t47=SdfN("110",8,false);
let t48=SdfN("116",8,false);
let t49=SdfN("34",8,false);
let t50=SdfN("58",8,false);
let t51=SdfBytes([t37,t38,t39,t40,t41,t42,t43,t44,t45,t46,t47,t48,t49,t50]);
return SdfConcatBytes(t36,t51);
}));
let t62=SdfKeep(t3,SdfScope((t53:SdfFrame)=>{
let t54=v214;
let t55=SdfGet(t54,1);
let t56=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t55);
if(SdfTag(t56)=="ok"){return SdfScope((t57:SdfFrame)=>{
let v218=SdfKeep(t57,SdfMove(SdfGet(t56,0)));
let t58=v218;
return t58;
});}
if(SdfTag(t56)=="err"){return SdfScope((t59:SdfFrame)=>{
let v219=SdfKeep(t59,SdfMove(SdfGet(t56,0)));
let t60=v219;
let t61=SdfPack("err", [t60]);
SdfExit("return",0,t61);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t52,t62);
}));
let t64=SdfN("125",8,false);
let t65=SdfBytes([t64]);
return SdfConcatBytes(t63,t65);
}));
return SdfPack("ok", [t66]);
}));
return t67;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161(v221:SdfValue,v222:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v221=SdfKeep(entry,v221);
v222=SdfKeep(entry,v222);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t88=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t87=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t84=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t45=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t35=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t32=SdfKeep(t5,SdfScope((t6:SdfFrame)=>{
let t7=SdfN("123",8,false);
let t8=SdfBytes([t7]);
let t9=SdfN("34",8,false);
let t10=SdfN("109",8,false);
let t11=SdfN("101",8,false);
let t12=SdfN("115",8,false);
let t13=SdfN("115",8,false);
let t14=SdfN("97",8,false);
let t15=SdfN("103",8,false);
let t16=SdfN("101",8,false);
let t17=SdfN("34",8,false);
let t18=SdfN("58",8,false);
let t19=SdfBytes([t9,t10,t11,t12,t13,t14,t15,t16,t17,t18]);
let t20=SdfConcatBytes(t8,t19);
let t31=SdfKeep(t6,SdfScope((t21:SdfFrame)=>{
let t22=v221;
let t23=SdfGet(t22,0);
let t24=v222;
let t25=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t23,t24);
if(SdfTag(t25)=="ok"){return SdfScope((t26:SdfFrame)=>{
let v223=SdfKeep(t26,SdfMove(SdfGet(t25,0)));
let t27=v223;
return t27;
});}
if(SdfTag(t25)=="err"){return SdfScope((t28:SdfFrame)=>{
let v224=SdfKeep(t28,SdfMove(SdfGet(t25,0)));
let t29=v224;
let t30=SdfPack("err", [t29]);
SdfExit("return",0,t30);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t20,t31);
}));
let t33=SdfN("44",8,false);
let t34=SdfBytes([t33]);
return SdfConcatBytes(t32,t34);
}));
let t36=SdfN("34",8,false);
let t37=SdfN("101",8,false);
let t38=SdfN("100",8,false);
let t39=SdfN("105",8,false);
let t40=SdfN("116",8,false);
let t41=SdfN("115",8,false);
let t42=SdfN("34",8,false);
let t43=SdfN("58",8,false);
let t44=SdfBytes([t36,t37,t38,t39,t40,t41,t42,t43]);
return SdfConcatBytes(t35,t44);
}));
let t83=SdfKeep(t3,SdfScope((t46:SdfFrame)=>{
return SdfScope((t47:SdfFrame)=>{
let t48=SdfN("91",8,false);
let t49=SdfBytes([t48]);
let v225=SdfKeep(t47,SdfMove(t49));
let t50=SdfBool(true);
let v228=SdfKeep(t47,SdfMove(t50));
let t51=v221;
let t52=SdfGet(t51,1);
SdfEach(t52,227,(t53:SdfValue)=>{
return SdfScope((t54:SdfFrame)=>{
let v226=SdfKeep(t54,SdfMove(t53));
let t77=SdfKeep(t54,SdfScope((t55:SdfFrame)=>{
let t66=SdfKeep(t55,SdfScope((t56:SdfFrame)=>{
let t57=v225;
let t65=SdfKeep(t56,SdfScope((t58:SdfFrame)=>{
let t59=v228;
if(SdfTest(t59)){return SdfScope((t60:SdfFrame)=>{
let t61=SdfBytes([]);
return t61;
});}
return SdfScope((t62:SdfFrame)=>{
let t63=SdfN("44",8,false);
let t64=SdfBytes([t63]);
return t64;
});
}));
return SdfConcatBytes(t57,t65);
}));
let t76=SdfKeep(t55,SdfScope((t67:SdfFrame)=>{
let t68=v226;
let t69=v222;
let t70=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154(t68,t69);
if(SdfTag(t70)=="ok"){return SdfScope((t71:SdfFrame)=>{
let v229=SdfKeep(t71,SdfMove(SdfGet(t70,0)));
let t72=v229;
return t72;
});}
if(SdfTag(t70)=="err"){return SdfScope((t73:SdfFrame)=>{
let v230=SdfKeep(t73,SdfMove(SdfGet(t70,0)));
let t74=v230;
let t75=SdfPack("err", [t74]);
SdfExit("return",0,t75);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t66,t76);
}));
v225=t77;
let t78=SdfBool(false);
v228=t78;
return SdfUnit();
});
});
let t79=v225;
let t80=SdfN("93",8,false);
let t81=SdfBytes([t80]);
let t82=SdfConcatBytes(t79,t81);
return t82;
});
}));
return SdfConcatBytes(t45,t83);
}));
let t85=SdfN("125",8,false);
let t86=SdfBytes([t85]);
return SdfConcatBytes(t84,t86);
}));
return SdfPack("ok", [t87]);
}));
return t88;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172(v232:SdfValue,v233:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v232=SdfKeep(entry,v232);
v233=SdfKeep(entry,v233);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t305=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t304=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t301=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t262=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t252=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t249=SdfKeep(t5,SdfScope((t6:SdfFrame)=>{
let t210=SdfKeep(t6,SdfScope((t7:SdfFrame)=>{
let t200=SdfKeep(t7,SdfScope((t8:SdfFrame)=>{
let t197=SdfKeep(t8,SdfScope((t9:SdfFrame)=>{
let t158=SdfKeep(t9,SdfScope((t10:SdfFrame)=>{
let t147=SdfKeep(t10,SdfScope((t11:SdfFrame)=>{
let t144=SdfKeep(t11,SdfScope((t12:SdfFrame)=>{
let t122=SdfKeep(t12,SdfScope((t13:SdfFrame)=>{
let t110=SdfKeep(t13,SdfScope((t14:SdfFrame)=>{
let t107=SdfKeep(t14,SdfScope((t15:SdfFrame)=>{
let t95=SdfKeep(t15,SdfScope((t16:SdfFrame)=>{
let t83=SdfKeep(t16,SdfScope((t17:SdfFrame)=>{
let t80=SdfKeep(t17,SdfScope((t18:SdfFrame)=>{
let t59=SdfKeep(t18,SdfScope((t19:SdfFrame)=>{
let t50=SdfKeep(t19,SdfScope((t20:SdfFrame)=>{
let t47=SdfKeep(t20,SdfScope((t21:SdfFrame)=>{
let t22=SdfN("123",8,false);
let t23=SdfBytes([t22]);
let t24=SdfN("34",8,false);
let t25=SdfN("115",8,false);
let t26=SdfN("101",8,false);
let t27=SdfN("118",8,false);
let t28=SdfN("101",8,false);
let t29=SdfN("114",8,false);
let t30=SdfN("105",8,false);
let t31=SdfN("116",8,false);
let t32=SdfN("121",8,false);
let t33=SdfN("34",8,false);
let t34=SdfN("58",8,false);
let t35=SdfBytes([t24,t25,t26,t27,t28,t29,t30,t31,t32,t33,t34]);
let t36=SdfConcatBytes(t23,t35);
let t46=SdfKeep(t21,SdfScope((t37:SdfFrame)=>{
let t38=v232;
let t39=SdfGet(t38,0);
let t40=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t39);
if(SdfTag(t40)=="ok"){return SdfScope((t41:SdfFrame)=>{
let v234=SdfKeep(t41,SdfMove(SdfGet(t40,0)));
let t42=v234;
return t42;
});}
if(SdfTag(t40)=="err"){return SdfScope((t43:SdfFrame)=>{
let v235=SdfKeep(t43,SdfMove(SdfGet(t40,0)));
let t44=v235;
let t45=SdfPack("err", [t44]);
SdfExit("return",0,t45);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t36,t46);
}));
let t48=SdfN("44",8,false);
let t49=SdfBytes([t48]);
return SdfConcatBytes(t47,t49);
}));
let t51=SdfN("34",8,false);
let t52=SdfN("99",8,false);
let t53=SdfN("111",8,false);
let t54=SdfN("100",8,false);
let t55=SdfN("101",8,false);
let t56=SdfN("34",8,false);
let t57=SdfN("58",8,false);
let t58=SdfBytes([t51,t52,t53,t54,t55,t56,t57]);
return SdfConcatBytes(t50,t58);
}));
let t79=SdfKeep(t18,SdfScope((t60:SdfFrame)=>{
let t61=v232;
let t62=SdfGet(t61,1);
if(SdfTag(t62)=="some"){return SdfScope((t63:SdfFrame)=>{
let v236=SdfKeep(t63,SdfMove(SdfGet(t62,0)));
let t72=SdfKeep(t63,SdfScope((t64:SdfFrame)=>{
let t65=v236;
let t66=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t65);
if(SdfTag(t66)=="ok"){return SdfScope((t67:SdfFrame)=>{
let v237=SdfKeep(t67,SdfMove(SdfGet(t66,0)));
let t68=v237;
return t68;
});}
if(SdfTag(t66)=="err"){return SdfScope((t69:SdfFrame)=>{
let v238=SdfKeep(t69,SdfMove(SdfGet(t66,0)));
let t70=v238;
let t71=SdfPack("err", [t70]);
SdfExit("return",0,t71);
return SdfUnit();
});}
return SdfFail();
}));
return t72;
});}
if(SdfTag(t62)=="none"){return SdfScope((t73:SdfFrame)=>{
let t74=SdfN("110",8,false);
let t75=SdfN("117",8,false);
let t76=SdfN("108",8,false);
let t77=SdfN("108",8,false);
let t78=SdfBytes([t74,t75,t76,t77]);
return t78;
});}
return SdfFail();
}));
return SdfConcatBytes(t59,t79);
}));
let t81=SdfN("44",8,false);
let t82=SdfBytes([t81]);
return SdfConcatBytes(t80,t82);
}));
let t84=SdfN("34",8,false);
let t85=SdfN("109",8,false);
let t86=SdfN("101",8,false);
let t87=SdfN("115",8,false);
let t88=SdfN("115",8,false);
let t89=SdfN("97",8,false);
let t90=SdfN("103",8,false);
let t91=SdfN("101",8,false);
let t92=SdfN("34",8,false);
let t93=SdfN("58",8,false);
let t94=SdfBytes([t84,t85,t86,t87,t88,t89,t90,t91,t92,t93]);
return SdfConcatBytes(t83,t94);
}));
let t106=SdfKeep(t15,SdfScope((t96:SdfFrame)=>{
let t97=v232;
let t98=SdfGet(t97,2);
let t99=v233;
let t100=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t98,t99);
if(SdfTag(t100)=="ok"){return SdfScope((t101:SdfFrame)=>{
let v239=SdfKeep(t101,SdfMove(SdfGet(t100,0)));
let t102=v239;
return t102;
});}
if(SdfTag(t100)=="err"){return SdfScope((t103:SdfFrame)=>{
let v240=SdfKeep(t103,SdfMove(SdfGet(t100,0)));
let t104=v240;
let t105=SdfPack("err", [t104]);
SdfExit("return",0,t105);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t95,t106);
}));
let t108=SdfN("44",8,false);
let t109=SdfBytes([t108]);
return SdfConcatBytes(t107,t109);
}));
let t111=SdfN("34",8,false);
let t112=SdfN("112",8,false);
let t113=SdfN("114",8,false);
let t114=SdfN("105",8,false);
let t115=SdfN("109",8,false);
let t116=SdfN("97",8,false);
let t117=SdfN("114",8,false);
let t118=SdfN("121",8,false);
let t119=SdfN("34",8,false);
let t120=SdfN("58",8,false);
let t121=SdfBytes([t111,t112,t113,t114,t115,t116,t117,t118,t119,t120]);
return SdfConcatBytes(t110,t121);
}));
let t143=SdfKeep(t12,SdfScope((t123:SdfFrame)=>{
let t124=v232;
let t125=SdfGet(t124,3);
if(SdfTag(t125)=="some"){return SdfScope((t126:SdfFrame)=>{
let v241=SdfKeep(t126,SdfMove(SdfGet(t125,0)));
let t136=SdfKeep(t126,SdfScope((t127:SdfFrame)=>{
let t128=v241;
let t129=v233;
let t130=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(t128,t129);
if(SdfTag(t130)=="ok"){return SdfScope((t131:SdfFrame)=>{
let v242=SdfKeep(t131,SdfMove(SdfGet(t130,0)));
let t132=v242;
return t132;
});}
if(SdfTag(t130)=="err"){return SdfScope((t133:SdfFrame)=>{
let v243=SdfKeep(t133,SdfMove(SdfGet(t130,0)));
let t134=v243;
let t135=SdfPack("err", [t134]);
SdfExit("return",0,t135);
return SdfUnit();
});}
return SdfFail();
}));
return t136;
});}
if(SdfTag(t125)=="none"){return SdfScope((t137:SdfFrame)=>{
let t138=SdfN("110",8,false);
let t139=SdfN("117",8,false);
let t140=SdfN("108",8,false);
let t141=SdfN("108",8,false);
let t142=SdfBytes([t138,t139,t140,t141]);
return t142;
});}
return SdfFail();
}));
return SdfConcatBytes(t122,t143);
}));
let t145=SdfN("44",8,false);
let t146=SdfBytes([t145]);
return SdfConcatBytes(t144,t146);
}));
let t148=SdfN("34",8,false);
let t149=SdfN("108",8,false);
let t150=SdfN("97",8,false);
let t151=SdfN("98",8,false);
let t152=SdfN("101",8,false);
let t153=SdfN("108",8,false);
let t154=SdfN("115",8,false);
let t155=SdfN("34",8,false);
let t156=SdfN("58",8,false);
let t157=SdfBytes([t148,t149,t150,t151,t152,t153,t154,t155,t156]);
return SdfConcatBytes(t147,t157);
}));
let t196=SdfKeep(t9,SdfScope((t159:SdfFrame)=>{
return SdfScope((t160:SdfFrame)=>{
let t161=SdfN("91",8,false);
let t162=SdfBytes([t161]);
let v244=SdfKeep(t160,SdfMove(t162));
let t163=SdfBool(true);
let v247=SdfKeep(t160,SdfMove(t163));
let t164=v232;
let t165=SdfGet(t164,4);
SdfEach(t165,246,(t166:SdfValue)=>{
return SdfScope((t167:SdfFrame)=>{
let v245=SdfKeep(t167,SdfMove(t166));
let t190=SdfKeep(t167,SdfScope((t168:SdfFrame)=>{
let t179=SdfKeep(t168,SdfScope((t169:SdfFrame)=>{
let t170=v244;
let t178=SdfKeep(t169,SdfScope((t171:SdfFrame)=>{
let t172=v247;
if(SdfTest(t172)){return SdfScope((t173:SdfFrame)=>{
let t174=SdfBytes([]);
return t174;
});}
return SdfScope((t175:SdfFrame)=>{
let t176=SdfN("44",8,false);
let t177=SdfBytes([t176]);
return t177;
});
}));
return SdfConcatBytes(t170,t178);
}));
let t189=SdfKeep(t168,SdfScope((t180:SdfFrame)=>{
let t181=v245;
let t182=v233;
let t183=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146(t181,t182);
if(SdfTag(t183)=="ok"){return SdfScope((t184:SdfFrame)=>{
let v248=SdfKeep(t184,SdfMove(SdfGet(t183,0)));
let t185=v248;
return t185;
});}
if(SdfTag(t183)=="err"){return SdfScope((t186:SdfFrame)=>{
let v249=SdfKeep(t186,SdfMove(SdfGet(t183,0)));
let t187=v249;
let t188=SdfPack("err", [t187]);
SdfExit("return",0,t188);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t179,t189);
}));
v244=t190;
let t191=SdfBool(false);
v247=t191;
return SdfUnit();
});
});
let t192=v244;
let t193=SdfN("93",8,false);
let t194=SdfBytes([t193]);
let t195=SdfConcatBytes(t192,t194);
return t195;
});
}));
return SdfConcatBytes(t158,t196);
}));
let t198=SdfN("44",8,false);
let t199=SdfBytes([t198]);
return SdfConcatBytes(t197,t199);
}));
let t201=SdfN("34",8,false);
let t202=SdfN("110",8,false);
let t203=SdfN("111",8,false);
let t204=SdfN("116",8,false);
let t205=SdfN("101",8,false);
let t206=SdfN("115",8,false);
let t207=SdfN("34",8,false);
let t208=SdfN("58",8,false);
let t209=SdfBytes([t201,t202,t203,t204,t205,t206,t207,t208]);
return SdfConcatBytes(t200,t209);
}));
let t248=SdfKeep(t6,SdfScope((t211:SdfFrame)=>{
return SdfScope((t212:SdfFrame)=>{
let t213=SdfN("91",8,false);
let t214=SdfBytes([t213]);
let v250=SdfKeep(t212,SdfMove(t214));
let t215=SdfBool(true);
let v253=SdfKeep(t212,SdfMove(t215));
let t216=v232;
let t217=SdfGet(t216,5);
SdfEach(t217,252,(t218:SdfValue)=>{
return SdfScope((t219:SdfFrame)=>{
let v251=SdfKeep(t219,SdfMove(t218));
let t242=SdfKeep(t219,SdfScope((t220:SdfFrame)=>{
let t231=SdfKeep(t220,SdfScope((t221:SdfFrame)=>{
let t222=v250;
let t230=SdfKeep(t221,SdfScope((t223:SdfFrame)=>{
let t224=v253;
if(SdfTest(t224)){return SdfScope((t225:SdfFrame)=>{
let t226=SdfBytes([]);
return t226;
});}
return SdfScope((t227:SdfFrame)=>{
let t228=SdfN("44",8,false);
let t229=SdfBytes([t228]);
return t229;
});
}));
return SdfConcatBytes(t222,t230);
}));
let t241=SdfKeep(t220,SdfScope((t232:SdfFrame)=>{
let t233=v251;
let t234=v233;
let t235=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t233,t234);
if(SdfTag(t235)=="ok"){return SdfScope((t236:SdfFrame)=>{
let v254=SdfKeep(t236,SdfMove(SdfGet(t235,0)));
let t237=v254;
return t237;
});}
if(SdfTag(t235)=="err"){return SdfScope((t238:SdfFrame)=>{
let v255=SdfKeep(t238,SdfMove(SdfGet(t235,0)));
let t239=v255;
let t240=SdfPack("err", [t239]);
SdfExit("return",0,t240);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t231,t241);
}));
v250=t242;
let t243=SdfBool(false);
v253=t243;
return SdfUnit();
});
});
let t244=v250;
let t245=SdfN("93",8,false);
let t246=SdfBytes([t245]);
let t247=SdfConcatBytes(t244,t246);
return t247;
});
}));
return SdfConcatBytes(t210,t248);
}));
let t250=SdfN("44",8,false);
let t251=SdfBytes([t250]);
return SdfConcatBytes(t249,t251);
}));
let t253=SdfN("34",8,false);
let t254=SdfN("102",8,false);
let t255=SdfN("105",8,false);
let t256=SdfN("120",8,false);
let t257=SdfN("101",8,false);
let t258=SdfN("115",8,false);
let t259=SdfN("34",8,false);
let t260=SdfN("58",8,false);
let t261=SdfBytes([t253,t254,t255,t256,t257,t258,t259,t260]);
return SdfConcatBytes(t252,t261);
}));
let t300=SdfKeep(t3,SdfScope((t263:SdfFrame)=>{
return SdfScope((t264:SdfFrame)=>{
let t265=SdfN("91",8,false);
let t266=SdfBytes([t265]);
let v256=SdfKeep(t264,SdfMove(t266));
let t267=SdfBool(true);
let v259=SdfKeep(t264,SdfMove(t267));
let t268=v232;
let t269=SdfGet(t268,6);
SdfEach(t269,258,(t270:SdfValue)=>{
return SdfScope((t271:SdfFrame)=>{
let v257=SdfKeep(t271,SdfMove(t270));
let t294=SdfKeep(t271,SdfScope((t272:SdfFrame)=>{
let t283=SdfKeep(t272,SdfScope((t273:SdfFrame)=>{
let t274=v256;
let t282=SdfKeep(t273,SdfScope((t275:SdfFrame)=>{
let t276=v259;
if(SdfTest(t276)){return SdfScope((t277:SdfFrame)=>{
let t278=SdfBytes([]);
return t278;
});}
return SdfScope((t279:SdfFrame)=>{
let t280=SdfN("44",8,false);
let t281=SdfBytes([t280]);
return t281;
});
}));
return SdfConcatBytes(t274,t282);
}));
let t293=SdfKeep(t272,SdfScope((t284:SdfFrame)=>{
let t285=v257;
let t286=v233;
let t287=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161(t285,t286);
if(SdfTag(t287)=="ok"){return SdfScope((t288:SdfFrame)=>{
let v260=SdfKeep(t288,SdfMove(SdfGet(t287,0)));
let t289=v260;
return t289;
});}
if(SdfTag(t287)=="err"){return SdfScope((t290:SdfFrame)=>{
let v261=SdfKeep(t290,SdfMove(SdfGet(t287,0)));
let t291=v261;
let t292=SdfPack("err", [t291]);
SdfExit("return",0,t292);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t283,t293);
}));
v256=t294;
let t295=SdfBool(false);
v259=t295;
return SdfUnit();
});
});
let t296=v256;
let t297=SdfN("93",8,false);
let t298=SdfBytes([t297]);
let t299=SdfConcatBytes(t296,t298);
return t299;
});
}));
return SdfConcatBytes(t262,t300);
}));
let t302=SdfN("125",8,false);
let t303=SdfBytes([t302]);
return SdfConcatBytes(t301,t303);
}));
return SdfPack("ok", [t304]);
}));
return t305;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203(v263:SdfValue,v264:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v263=SdfKeep(entry,v263);
v264=SdfKeep(entry,v264);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t64=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t63=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t60=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t4=SdfN("123",8,false);
let t5=SdfBytes([t4]);
let t6=SdfN("34",8,false);
let t7=SdfN("100",8,false);
let t8=SdfN("105",8,false);
let t9=SdfN("97",8,false);
let t10=SdfN("103",8,false);
let t11=SdfN("110",8,false);
let t12=SdfN("111",8,false);
let t13=SdfN("115",8,false);
let t14=SdfN("116",8,false);
let t15=SdfN("105",8,false);
let t16=SdfN("99",8,false);
let t17=SdfN("115",8,false);
let t18=SdfN("34",8,false);
let t19=SdfN("58",8,false);
let t20=SdfBytes([t6,t7,t8,t9,t10,t11,t12,t13,t14,t15,t16,t17,t18,t19]);
let t21=SdfConcatBytes(t5,t20);
let t59=SdfKeep(t3,SdfScope((t22:SdfFrame)=>{
return SdfScope((t23:SdfFrame)=>{
let t24=SdfN("91",8,false);
let t25=SdfBytes([t24]);
let v265=SdfKeep(t23,SdfMove(t25));
let t26=SdfBool(true);
let v268=SdfKeep(t23,SdfMove(t26));
let t27=v263;
let t28=SdfGet(t27,0);
SdfEach(t28,267,(t29:SdfValue)=>{
return SdfScope((t30:SdfFrame)=>{
let v266=SdfKeep(t30,SdfMove(t29));
let t53=SdfKeep(t30,SdfScope((t31:SdfFrame)=>{
let t42=SdfKeep(t31,SdfScope((t32:SdfFrame)=>{
let t33=v265;
let t41=SdfKeep(t32,SdfScope((t34:SdfFrame)=>{
let t35=v268;
if(SdfTest(t35)){return SdfScope((t36:SdfFrame)=>{
let t37=SdfBytes([]);
return t37;
});}
return SdfScope((t38:SdfFrame)=>{
let t39=SdfN("44",8,false);
let t40=SdfBytes([t39]);
return t40;
});
}));
return SdfConcatBytes(t33,t41);
}));
let t52=SdfKeep(t31,SdfScope((t43:SdfFrame)=>{
let t44=v266;
let t45=v264;
let t46=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172(t44,t45);
if(SdfTag(t46)=="ok"){return SdfScope((t47:SdfFrame)=>{
let v269=SdfKeep(t47,SdfMove(SdfGet(t46,0)));
let t48=v269;
return t48;
});}
if(SdfTag(t46)=="err"){return SdfScope((t49:SdfFrame)=>{
let v270=SdfKeep(t49,SdfMove(SdfGet(t46,0)));
let t50=v270;
let t51=SdfPack("err", [t50]);
SdfExit("return",0,t51);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t42,t52);
}));
v265=t53;
let t54=SdfBool(false);
v268=t54;
return SdfUnit();
});
});
let t55=v265;
let t56=SdfN("93",8,false);
let t57=SdfBytes([t56]);
let t58=SdfConcatBytes(t55,t57);
return t58;
});
}));
return SdfConcatBytes(t21,t59);
}));
let t61=SdfN("125",8,false);
let t62=SdfBytes([t61]);
return SdfConcatBytes(t60,t62);
}));
return SdfPack("ok", [t63]);
}));
return t64;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212(v272:SdfValue,v273:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v272=SdfKeep(entry,v272);
v273=SdfKeep(entry,v273);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t12=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t11=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t3=v272;
let t4=v273;
let t5=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203(t3,t4);
if(SdfTag(t5)=="ok"){return SdfScope((t6:SdfFrame)=>{
let v274=SdfKeep(t6,SdfMove(SdfGet(t5,0)));
let t7=v274;
return t7;
});}
if(SdfTag(t5)=="err"){return SdfScope((t8:SdfFrame)=>{
let v275=SdfKeep(t8,SdfMove(SdfGet(t5,0)));
let t9=v275;
let t10=SdfPack("err", [t9]);
SdfExit("return",0,t10);
return SdfUnit();
});}
return SdfFail();
}));
return SdfPack("ok", [t11]);
}));
return t12;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(v277:SdfValue,v278:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v277=SdfKeep(entry,v277);
v278=SdfKeep(entry,v278);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t10=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t2=v277;
let t3=v278;
let t4=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(t2,t3);
if(SdfTag(t4)=="ok"){return SdfScope((t5:SdfFrame)=>{
let v280=SdfKeep(t5,SdfMove(SdfGet(t4,0)));
let t6=v280;
return t6;
});}
if(SdfTag(t4)=="err"){return SdfScope((t7:SdfFrame)=>{
let v281=SdfKeep(t7,SdfMove(SdfGet(t4,0)));
let t8=v281;
let t9=SdfPack("err", [t8]);
SdfExit("return",0,t9);
return SdfUnit();
});}
return SdfFail();
}));
let v279=SdfKeep(t0,SdfMove(t10));
let t131=SdfKeep(t0,SdfScope((t11:SdfFrame)=>{
let t130=SdfKeep(t11,SdfScope((t12:SdfFrame)=>{
let t113=SdfKeep(t12,SdfScope((t13:SdfFrame)=>{
let t34=SdfKeep(t13,SdfScope((t14:SdfFrame)=>{
let t15=SdfN("32",8,false);
let t16=SdfN("32",8,false);
let t17=SdfN("45",8,false);
let t18=SdfN("45",8,false);
let t19=SdfN("62",8,false);
let t20=SdfN("32",8,false);
let t21=SdfBytes([t15,t16,t17,t18,t19,t20]);
let t33=SdfKeep(t14,SdfScope((t22:SdfFrame)=>{
let t23=v279;
let t24=SdfGet(t23,0);
let t25=SdfGet(t24,0);
let t26=SdfN("18446744073709551615",64,false);
let t27=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t25,t26);
if(SdfTag(t27)=="ok"){return SdfScope((t28:SdfFrame)=>{
let v282=SdfKeep(t28,SdfMove(SdfGet(t27,0)));
let t29=v282;
return t29;
});}
if(SdfTag(t27)=="err"){return SdfScope((t30:SdfFrame)=>{
let v283=SdfKeep(t30,SdfMove(SdfGet(t27,0)));
let t31=SdfText("invalid-text");
let t32=SdfPack("err", [t31]);
SdfExit("return",0,t32);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t21,t33);
}));
let t112=SdfKeep(t13,SdfScope((t35:SdfFrame)=>{
let t36=v279;
let t37=SdfGet(t36,0);
let t38=SdfGet(t37,3);
if(SdfTag(t38)=="some"){return SdfScope((t39:SdfFrame)=>{
let v288=SdfKeep(t39,SdfMove(SdfGet(t38,0)));
let t71=SdfKeep(t39,SdfScope((t40:SdfFrame)=>{
let t59=SdfKeep(t40,SdfScope((t41:SdfFrame)=>{
let t56=SdfKeep(t41,SdfScope((t42:SdfFrame)=>{
let t43=SdfN("58",8,false);
let t44=SdfBytes([t43]);
let t55=SdfKeep(t42,SdfScope((t45:SdfFrame)=>{
let t46=v288;
let t47=SdfGet(t46,0);
let t48=SdfGet(t47,1);
let t49=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t48);
if(SdfTag(t49)=="ok"){return SdfScope((t50:SdfFrame)=>{
let v289=SdfKeep(t50,SdfMove(SdfGet(t49,0)));
let t51=v289;
return t51;
});}
if(SdfTag(t49)=="err"){return SdfScope((t52:SdfFrame)=>{
let v290=SdfKeep(t52,SdfMove(SdfGet(t49,0)));
let t53=v290;
let t54=SdfPack("err", [t53]);
SdfExit("return",0,t54);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t44,t55);
}));
let t57=SdfN("58",8,false);
let t58=SdfBytes([t57]);
return SdfConcatBytes(t56,t58);
}));
let t70=SdfKeep(t40,SdfScope((t60:SdfFrame)=>{
let t61=v288;
let t62=SdfGet(t61,0);
let t63=SdfGet(t62,2);
let t64=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t63);
if(SdfTag(t64)=="ok"){return SdfScope((t65:SdfFrame)=>{
let v291=SdfKeep(t65,SdfMove(SdfGet(t64,0)));
let t66=v291;
return t66;
});}
if(SdfTag(t64)=="err"){return SdfScope((t67:SdfFrame)=>{
let v292=SdfKeep(t67,SdfMove(SdfGet(t64,0)));
let t68=v292;
let t69=SdfPack("err", [t68]);
SdfExit("return",0,t69);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t59,t70);
}));
return t71;
});}
if(SdfTag(t38)=="none"){return SdfScope((t72:SdfFrame)=>{
let t111=SdfKeep(t72,SdfScope((t73:SdfFrame)=>{
let t99=SdfKeep(t73,SdfScope((t74:SdfFrame)=>{
let t95=SdfKeep(t74,SdfScope((t75:SdfFrame)=>{
let t76=SdfN("58",8,false);
let t77=SdfN("98",8,false);
let t78=SdfN("121",8,false);
let t79=SdfN("116",8,false);
let t80=SdfN("101",8,false);
let t81=SdfN("115",8,false);
let t82=SdfN("32",8,false);
let t83=SdfBytes([t76,t77,t78,t79,t80,t81,t82]);
let t94=SdfKeep(t75,SdfScope((t84:SdfFrame)=>{
let t85=v279;
let t86=SdfGet(t85,0);
let t87=SdfGet(t86,1);
let t88=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t87);
if(SdfTag(t88)=="ok"){return SdfScope((t89:SdfFrame)=>{
let v284=SdfKeep(t89,SdfMove(SdfGet(t88,0)));
let t90=v284;
return t90;
});}
if(SdfTag(t88)=="err"){return SdfScope((t91:SdfFrame)=>{
let v285=SdfKeep(t91,SdfMove(SdfGet(t88,0)));
let t92=v285;
let t93=SdfPack("err", [t92]);
SdfExit("return",0,t93);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t83,t94);
}));
let t96=SdfN("46",8,false);
let t97=SdfN("46",8,false);
let t98=SdfBytes([t96,t97]);
return SdfConcatBytes(t95,t98);
}));
let t110=SdfKeep(t73,SdfScope((t100:SdfFrame)=>{
let t101=v279;
let t102=SdfGet(t101,0);
let t103=SdfGet(t102,2);
let t104=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t103);
if(SdfTag(t104)=="ok"){return SdfScope((t105:SdfFrame)=>{
let v286=SdfKeep(t105,SdfMove(SdfGet(t104,0)));
let t106=v286;
return t106;
});}
if(SdfTag(t104)=="err"){return SdfScope((t107:SdfFrame)=>{
let v287=SdfKeep(t107,SdfMove(SdfGet(t104,0)));
let t108=v287;
let t109=SdfPack("err", [t108]);
SdfExit("return",0,t109);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t99,t110);
}));
return t111;
});}
return SdfFail();
}));
return SdfConcatBytes(t34,t112);
}));
let t129=SdfKeep(t12,SdfScope((t114:SdfFrame)=>{
let t115=v279;
let t116=SdfGet(t115,1);
if(SdfTag(t116)=="some"){return SdfScope((t117:SdfFrame)=>{
let v293=SdfKeep(t117,SdfMove(SdfGet(t116,0)));
let t118=SdfN("10",8,false);
let t119=SdfN("32",8,false);
let t120=SdfN("32",8,false);
let t121=SdfN("124",8,false);
let t122=SdfN("32",8,false);
let t123=SdfBytes([t118,t119,t120,t121,t122]);
let t124=v293;
let t125=SdfGet(t124,4);
let t126=SdfConcatBytes(t123,t125);
return t126;
});}
if(SdfTag(t116)=="none"){return SdfScope((t127:SdfFrame)=>{
let t128=SdfBytes([]);
return t128;
});}
return SdfFail();
}));
return SdfConcatBytes(t113,t129);
}));
return SdfPack("ok", [t130]);
}));
return t131;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235(v295:SdfValue,v296:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v295=SdfKeep(entry,v295);
v296=SdfKeep(entry,v296);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t332=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t331=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t204=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t153=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t84=SdfKeep(t4,SdfScope((t5:SdfFrame)=>{
let t62=SdfKeep(t5,SdfScope((t6:SdfFrame)=>{
let t49=SdfKeep(t6,SdfScope((t7:SdfFrame)=>{
let t45=SdfKeep(t7,SdfScope((t8:SdfFrame)=>{
let t19=SdfKeep(t8,SdfScope((t9:SdfFrame)=>{
let t10=v295;
let t11=SdfGet(t10,0);
let t12=SdfN("18446744073709551615",64,false);
let t13=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t11,t12);
if(SdfTag(t13)=="ok"){return SdfScope((t14:SdfFrame)=>{
let v297=SdfKeep(t14,SdfMove(SdfGet(t13,0)));
let t15=v297;
return t15;
});}
if(SdfTag(t13)=="err"){return SdfScope((t16:SdfFrame)=>{
let v298=SdfKeep(t16,SdfMove(SdfGet(t13,0)));
let t17=SdfText("invalid-text");
let t18=SdfPack("err", [t17]);
SdfExit("return",0,t18);
return SdfUnit();
});}
return SdfFail();
}));
let t44=SdfKeep(t8,SdfScope((t20:SdfFrame)=>{
let t21=v295;
let t22=SdfGet(t21,1);
if(SdfTag(t22)=="some"){return SdfScope((t23:SdfFrame)=>{
let v299=SdfKeep(t23,SdfMove(SdfGet(t22,0)));
let t41=SdfKeep(t23,SdfScope((t24:SdfFrame)=>{
let t38=SdfKeep(t24,SdfScope((t25:SdfFrame)=>{
let t26=SdfN("91",8,false);
let t27=SdfBytes([t26]);
let t37=SdfKeep(t25,SdfScope((t28:SdfFrame)=>{
let t29=v299;
let t30=SdfN("18446744073709551615",64,false);
let t31=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t29,t30);
if(SdfTag(t31)=="ok"){return SdfScope((t32:SdfFrame)=>{
let v300=SdfKeep(t32,SdfMove(SdfGet(t31,0)));
let t33=v300;
return t33;
});}
if(SdfTag(t31)=="err"){return SdfScope((t34:SdfFrame)=>{
let v301=SdfKeep(t34,SdfMove(SdfGet(t31,0)));
let t35=SdfText("invalid-text");
let t36=SdfPack("err", [t35]);
SdfExit("return",0,t36);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t27,t37);
}));
let t39=SdfN("93",8,false);
let t40=SdfBytes([t39]);
return SdfConcatBytes(t38,t40);
}));
return t41;
});}
if(SdfTag(t22)=="none"){return SdfScope((t42:SdfFrame)=>{
let t43=SdfBytes([]);
return t43;
});}
return SdfFail();
}));
return SdfConcatBytes(t19,t44);
}));
let t46=SdfN("58",8,false);
let t47=SdfN("32",8,false);
let t48=SdfBytes([t46,t47]);
return SdfConcatBytes(t45,t48);
}));
let t61=SdfKeep(t6,SdfScope((t50:SdfFrame)=>{
let t51=v295;
let t52=SdfGet(t51,2);
let t53=SdfGet(t52,0);
let t54=SdfN("18446744073709551615",64,false);
let t55=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t53,t54);
if(SdfTag(t55)=="ok"){return SdfScope((t56:SdfFrame)=>{
let v302=SdfKeep(t56,SdfMove(SdfGet(t55,0)));
let t57=v302;
return t57;
});}
if(SdfTag(t55)=="err"){return SdfScope((t58:SdfFrame)=>{
let v303=SdfKeep(t58,SdfMove(SdfGet(t55,0)));
let t59=SdfText("invalid-text");
let t60=SdfPack("err", [t59]);
SdfExit("return",0,t60);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t49,t61);
}));
let t83=SdfKeep(t5,SdfScope((t63:SdfFrame)=>{
let t64=v295;
let t65=SdfGet(t64,3);
if(SdfTag(t65)=="some"){return SdfScope((t66:SdfFrame)=>{
let v304=SdfKeep(t66,SdfMove(SdfGet(t65,0)));
let t80=SdfKeep(t66,SdfScope((t67:SdfFrame)=>{
let t68=SdfN("10",8,false);
let t69=SdfBytes([t68]);
let t79=SdfKeep(t67,SdfScope((t70:SdfFrame)=>{
let t71=v304;
let t72=v296;
let t73=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(t71,t72);
if(SdfTag(t73)=="ok"){return SdfScope((t74:SdfFrame)=>{
let v305=SdfKeep(t74,SdfMove(SdfGet(t73,0)));
let t75=v305;
return t75;
});}
if(SdfTag(t73)=="err"){return SdfScope((t76:SdfFrame)=>{
let v306=SdfKeep(t76,SdfMove(SdfGet(t73,0)));
let t77=v306;
let t78=SdfPack("err", [t77]);
SdfExit("return",0,t78);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t69,t79);
}));
return t80;
});}
if(SdfTag(t65)=="none"){return SdfScope((t81:SdfFrame)=>{
let t82=SdfBytes([]);
return t82;
});}
return SdfFail();
}));
return SdfConcatBytes(t62,t83);
}));
let t152=SdfKeep(t4,SdfScope((t85:SdfFrame)=>{
return SdfScope((t86:SdfFrame)=>{
let t87=SdfBytes([]);
let v307=SdfKeep(t86,SdfMove(t87));
let t88=SdfBool(true);
let v310=SdfKeep(t86,SdfMove(t88));
let t89=v295;
let t90=SdfGet(t89,4);
SdfEach(t90,309,(t91:SdfValue)=>{
return SdfScope((t92:SdfFrame)=>{
let v308=SdfKeep(t92,SdfMove(t91));
let t147=SdfKeep(t92,SdfScope((t93:SdfFrame)=>{
let t103=SdfKeep(t93,SdfScope((t94:SdfFrame)=>{
let t95=v307;
let t102=SdfKeep(t94,SdfScope((t96:SdfFrame)=>{
let t97=v310;
if(SdfTest(t97)){return SdfScope((t98:SdfFrame)=>{
let t99=SdfBytes([]);
return t99;
});}
return SdfScope((t100:SdfFrame)=>{
let t101=SdfBytes([]);
return t101;
});
}));
return SdfConcatBytes(t95,t102);
}));
let t146=SdfKeep(t93,SdfScope((t104:SdfFrame)=>{
let t119=SdfKeep(t104,SdfScope((t105:SdfFrame)=>{
let t106=SdfN("10",8,false);
let t107=SdfBytes([t106]);
let t118=SdfKeep(t105,SdfScope((t108:SdfFrame)=>{
let t109=v308;
let t110=SdfGet(t109,0);
let t111=v296;
let t112=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(t110,t111);
if(SdfTag(t112)=="ok"){return SdfScope((t113:SdfFrame)=>{
let v311=SdfKeep(t113,SdfMove(SdfGet(t112,0)));
let t114=v311;
return t114;
});}
if(SdfTag(t112)=="err"){return SdfScope((t115:SdfFrame)=>{
let v312=SdfKeep(t115,SdfMove(SdfGet(t112,0)));
let t116=v312;
let t117=SdfPack("err", [t116]);
SdfExit("return",0,t117);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t107,t118);
}));
let t145=SdfKeep(t104,SdfScope((t120:SdfFrame)=>{
let t121=v308;
let t122=SdfGet(t121,1);
if(SdfTag(t122)=="some"){return SdfScope((t123:SdfFrame)=>{
let v313=SdfKeep(t123,SdfMove(SdfGet(t122,0)));
let t142=SdfKeep(t123,SdfScope((t124:SdfFrame)=>{
let t125=SdfN("10",8,false);
let t126=SdfN("32",8,false);
let t127=SdfN("32",8,false);
let t128=SdfN("61",8,false);
let t129=SdfN("32",8,false);
let t130=SdfBytes([t125,t126,t127,t128,t129]);
let t141=SdfKeep(t124,SdfScope((t131:SdfFrame)=>{
let t132=v313;
let t133=SdfGet(t132,0);
let t134=SdfN("18446744073709551615",64,false);
let t135=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t133,t134);
if(SdfTag(t135)=="ok"){return SdfScope((t136:SdfFrame)=>{
let v314=SdfKeep(t136,SdfMove(SdfGet(t135,0)));
let t137=v314;
return t137;
});}
if(SdfTag(t135)=="err"){return SdfScope((t138:SdfFrame)=>{
let v315=SdfKeep(t138,SdfMove(SdfGet(t135,0)));
let t139=SdfText("invalid-text");
let t140=SdfPack("err", [t139]);
SdfExit("return",0,t140);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t130,t141);
}));
return t142;
});}
if(SdfTag(t122)=="none"){return SdfScope((t143:SdfFrame)=>{
let t144=SdfBytes([]);
return t144;
});}
return SdfFail();
}));
return SdfConcatBytes(t119,t145);
}));
return SdfConcatBytes(t103,t146);
}));
v307=t147;
let t148=SdfBool(false);
v310=t148;
return SdfUnit();
});
});
let t149=v307;
let t150=SdfBytes([]);
let t151=SdfConcatBytes(t149,t150);
return t151;
});
}));
return SdfConcatBytes(t84,t152);
}));
let t203=SdfKeep(t3,SdfScope((t154:SdfFrame)=>{
return SdfScope((t155:SdfFrame)=>{
let t156=SdfBytes([]);
let v316=SdfKeep(t155,SdfMove(t156));
let t157=SdfBool(true);
let v319=SdfKeep(t155,SdfMove(t157));
let t158=v295;
let t159=SdfGet(t158,5);
SdfEach(t159,318,(t160:SdfValue)=>{
return SdfScope((t161:SdfFrame)=>{
let v317=SdfKeep(t161,SdfMove(t160));
let t198=SdfKeep(t161,SdfScope((t162:SdfFrame)=>{
let t172=SdfKeep(t162,SdfScope((t163:SdfFrame)=>{
let t164=v316;
let t171=SdfKeep(t163,SdfScope((t165:SdfFrame)=>{
let t166=v319;
if(SdfTest(t166)){return SdfScope((t167:SdfFrame)=>{
let t168=SdfBytes([]);
return t168;
});}
return SdfScope((t169:SdfFrame)=>{
let t170=SdfBytes([]);
return t170;
});
}));
return SdfConcatBytes(t164,t171);
}));
let t197=SdfKeep(t162,SdfScope((t173:SdfFrame)=>{
let t174=SdfN("10",8,false);
let t175=SdfN("32",8,false);
let t176=SdfN("32",8,false);
let t177=SdfN("61",8,false);
let t178=SdfN("32",8,false);
let t179=SdfN("110",8,false);
let t180=SdfN("111",8,false);
let t181=SdfN("116",8,false);
let t182=SdfN("101",8,false);
let t183=SdfN("58",8,false);
let t184=SdfN("32",8,false);
let t185=SdfBytes([t174,t175,t176,t177,t178,t179,t180,t181,t182,t183,t184]);
let t196=SdfKeep(t173,SdfScope((t186:SdfFrame)=>{
let t187=v317;
let t188=SdfGet(t187,0);
let t189=SdfN("18446744073709551615",64,false);
let t190=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t188,t189);
if(SdfTag(t190)=="ok"){return SdfScope((t191:SdfFrame)=>{
let v320=SdfKeep(t191,SdfMove(SdfGet(t190,0)));
let t192=v320;
return t192;
});}
if(SdfTag(t190)=="err"){return SdfScope((t193:SdfFrame)=>{
let v321=SdfKeep(t193,SdfMove(SdfGet(t190,0)));
let t194=SdfText("invalid-text");
let t195=SdfPack("err", [t194]);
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
let t199=SdfBool(false);
v319=t199;
return SdfUnit();
});
});
let t200=v316;
let t201=SdfBytes([]);
let t202=SdfConcatBytes(t200,t201);
return t202;
});
}));
return SdfConcatBytes(t153,t203);
}));
let t330=SdfKeep(t2,SdfScope((t205:SdfFrame)=>{
return SdfScope((t206:SdfFrame)=>{
let t207=SdfBytes([]);
let v322=SdfKeep(t206,SdfMove(t207));
let t208=SdfBool(true);
let v325=SdfKeep(t206,SdfMove(t208));
let t209=v295;
let t210=SdfGet(t209,6);
SdfEach(t210,324,(t211:SdfValue)=>{
return SdfScope((t212:SdfFrame)=>{
let v323=SdfKeep(t212,SdfMove(t211));
let t325=SdfKeep(t212,SdfScope((t213:SdfFrame)=>{
let t223=SdfKeep(t213,SdfScope((t214:SdfFrame)=>{
let t215=v322;
let t222=SdfKeep(t214,SdfScope((t216:SdfFrame)=>{
let t217=v325;
if(SdfTest(t217)){return SdfScope((t218:SdfFrame)=>{
let t219=SdfBytes([]);
return t219;
});}
return SdfScope((t220:SdfFrame)=>{
let t221=SdfBytes([]);
return t221;
});
}));
return SdfConcatBytes(t215,t222);
}));
let t324=SdfKeep(t213,SdfScope((t224:SdfFrame)=>{
let t250=SdfKeep(t224,SdfScope((t225:SdfFrame)=>{
let t226=SdfN("10",8,false);
let t227=SdfN("32",8,false);
let t228=SdfN("32",8,false);
let t229=SdfN("61",8,false);
let t230=SdfN("32",8,false);
let t231=SdfN("104",8,false);
let t232=SdfN("101",8,false);
let t233=SdfN("108",8,false);
let t234=SdfN("112",8,false);
let t235=SdfN("58",8,false);
let t236=SdfN("32",8,false);
let t237=SdfBytes([t226,t227,t228,t229,t230,t231,t232,t233,t234,t235,t236]);
let t249=SdfKeep(t225,SdfScope((t238:SdfFrame)=>{
let t239=v323;
let t240=SdfGet(t239,0);
let t241=SdfGet(t240,0);
let t242=SdfN("18446744073709551615",64,false);
let t243=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t241,t242);
if(SdfTag(t243)=="ok"){return SdfScope((t244:SdfFrame)=>{
let v326=SdfKeep(t244,SdfMove(SdfGet(t243,0)));
let t245=v326;
return t245;
});}
if(SdfTag(t243)=="err"){return SdfScope((t246:SdfFrame)=>{
let v327=SdfKeep(t246,SdfMove(SdfGet(t243,0)));
let t247=SdfText("invalid-text");
let t248=SdfPack("err", [t247]);
SdfExit("return",0,t248);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t237,t249);
}));
let t323=SdfKeep(t224,SdfScope((t251:SdfFrame)=>{
return SdfScope((t252:SdfFrame)=>{
let t253=SdfBytes([]);
let v328=SdfKeep(t252,SdfMove(t253));
let t254=SdfBool(true);
let v331=SdfKeep(t252,SdfMove(t254));
let t255=v323;
let t256=SdfGet(t255,1);
SdfEach(t256,330,(t257:SdfValue)=>{
return SdfScope((t258:SdfFrame)=>{
let v329=SdfKeep(t258,SdfMove(t257));
let t318=SdfKeep(t258,SdfScope((t259:SdfFrame)=>{
let t269=SdfKeep(t259,SdfScope((t260:SdfFrame)=>{
let t261=v328;
let t268=SdfKeep(t260,SdfScope((t262:SdfFrame)=>{
let t263=v331;
if(SdfTest(t263)){return SdfScope((t264:SdfFrame)=>{
let t265=SdfBytes([]);
return t265;
});}
return SdfScope((t266:SdfFrame)=>{
let t267=SdfBytes([]);
return t267;
});
}));
return SdfConcatBytes(t261,t268);
}));
let t317=SdfKeep(t259,SdfScope((t270:SdfFrame)=>{
let t306=SdfKeep(t270,SdfScope((t271:SdfFrame)=>{
let t286=SdfKeep(t271,SdfScope((t272:SdfFrame)=>{
let t273=SdfN("10",8,false);
let t274=SdfBytes([t273]);
let t285=SdfKeep(t272,SdfScope((t275:SdfFrame)=>{
let t276=v329;
let t277=SdfGet(t276,0);
let t278=v296;
let t279=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(t277,t278);
if(SdfTag(t279)=="ok"){return SdfScope((t280:SdfFrame)=>{
let v332=SdfKeep(t280,SdfMove(SdfGet(t279,0)));
let t281=v332;
return t281;
});}
if(SdfTag(t279)=="err"){return SdfScope((t282:SdfFrame)=>{
let v333=SdfKeep(t282,SdfMove(SdfGet(t279,0)));
let t283=v333;
let t284=SdfPack("err", [t283]);
SdfExit("return",0,t284);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t274,t285);
}));
let t287=SdfN("10",8,false);
let t288=SdfN("32",8,false);
let t289=SdfN("32",8,false);
let t290=SdfN("61",8,false);
let t291=SdfN("32",8,false);
let t292=SdfN("114",8,false);
let t293=SdfN("101",8,false);
let t294=SdfN("112",8,false);
let t295=SdfN("108",8,false);
let t296=SdfN("97",8,false);
let t297=SdfN("99",8,false);
let t298=SdfN("101",8,false);
let t299=SdfN("109",8,false);
let t300=SdfN("101",8,false);
let t301=SdfN("110",8,false);
let t302=SdfN("116",8,false);
let t303=SdfN("58",8,false);
let t304=SdfN("32",8,false);
let t305=SdfBytes([t287,t288,t289,t290,t291,t292,t293,t294,t295,t296,t297,t298,t299,t300,t301,t302,t303,t304]);
return SdfConcatBytes(t286,t305);
}));
let t316=SdfKeep(t270,SdfScope((t307:SdfFrame)=>{
let t308=v329;
let t309=SdfGet(t308,1);
let t310=SdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t309);
if(SdfTag(t310)=="ok"){return SdfScope((t311:SdfFrame)=>{
let v334=SdfKeep(t311,SdfMove(SdfGet(t310,0)));
let t312=v334;
return t312;
});}
if(SdfTag(t310)=="err"){return SdfScope((t313:SdfFrame)=>{
let v335=SdfKeep(t313,SdfMove(SdfGet(t310,0)));
let t314=v335;
let t315=SdfPack("err", [t314]);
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
let t319=SdfBool(false);
v331=t319;
return SdfUnit();
});
});
let t320=v328;
let t321=SdfBytes([]);
let t322=SdfConcatBytes(t320,t321);
return t322;
});
}));
return SdfConcatBytes(t250,t323);
}));
return SdfConcatBytes(t223,t324);
}));
v322=t325;
let t326=SdfBool(false);
v325=t326;
return SdfUnit();
});
});
let t327=v322;
let t328=SdfBytes([]);
let t329=SdfConcatBytes(t327,t328);
return t329;
});
}));
return SdfConcatBytes(t204,t330);
}));
return SdfPack("ok", [t331]);
}));
return t332;
}));
});
});}
function SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277(v337:SdfValue,v338:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v337=SdfKeep(entry,v337);
v338=SdfKeep(entry,v338);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t38=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t37=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
return SdfScope((t3:SdfFrame)=>{
let t4=SdfBytes([]);
let v339=SdfKeep(t3,SdfMove(t4));
let t5=SdfBool(true);
let v342=SdfKeep(t3,SdfMove(t5));
let t6=v337;
let t7=SdfGet(t6,0);
SdfEach(t7,341,(t8:SdfValue)=>{
return SdfScope((t9:SdfFrame)=>{
let v340=SdfKeep(t9,SdfMove(t8));
let t32=SdfKeep(t9,SdfScope((t10:SdfFrame)=>{
let t21=SdfKeep(t10,SdfScope((t11:SdfFrame)=>{
let t12=v339;
let t20=SdfKeep(t11,SdfScope((t13:SdfFrame)=>{
let t14=v342;
if(SdfTest(t14)){return SdfScope((t15:SdfFrame)=>{
let t16=SdfBytes([]);
return t16;
});}
return SdfScope((t17:SdfFrame)=>{
let t18=SdfN("10",8,false);
let t19=SdfBytes([t18]);
return t19;
});
}));
return SdfConcatBytes(t12,t20);
}));
let t31=SdfKeep(t10,SdfScope((t22:SdfFrame)=>{
let t23=v340;
let t24=v338;
let t25=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235(t23,t24);
if(SdfTag(t25)=="ok"){return SdfScope((t26:SdfFrame)=>{
let v343=SdfKeep(t26,SdfMove(SdfGet(t25,0)));
let t27=v343;
return t27;
});}
if(SdfTag(t25)=="err"){return SdfScope((t28:SdfFrame)=>{
let v344=SdfKeep(t28,SdfMove(SdfGet(t25,0)));
let t29=v344;
let t30=SdfPack("err", [t29]);
SdfExit("return",0,t30);
return SdfUnit();
});}
return SdfFail();
}));
return SdfConcatBytes(t21,t31);
}));
v339=t32;
let t33=SdfBool(false);
v342=t33;
return SdfUnit();
});
});
let t34=v339;
let t35=SdfBytes([]);
let t36=SdfConcatBytes(t34,t35);
return t36;
});
}));
return SdfPack("ok", [t37]);
}));
return t38;
}));
});
});}
export function SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman(v346:SdfValue,v347:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v346=SdfKeep(entry,v346);
v347=SdfKeep(entry,v347);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t22=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t21=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t15=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t13=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t5=v346;
let t6=v347;
let t7=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277(t5,t6);
if(SdfTag(t7)=="ok"){return SdfScope((t8:SdfFrame)=>{
let v348=SdfKeep(t8,SdfMove(SdfGet(t7,0)));
let t9=v348;
return t9;
});}
if(SdfTag(t7)=="err"){return SdfScope((t10:SdfFrame)=>{
let v349=SdfKeep(t10,SdfMove(SdfGet(t7,0)));
let t11=v349;
let t12=SdfPack("err", [t11]);
SdfExit("return",0,t12);
return SdfUnit();
});}
return SdfFail();
}));
let t14=SdfN("18446744073709551615",64,false);
return SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t13,t14);
}));
if(SdfTag(t15)=="ok"){return SdfScope((t16:SdfFrame)=>{
let v350=SdfKeep(t16,SdfMove(SdfGet(t15,0)));
let t17=v350;
return t17;
});}
if(SdfTag(t15)=="err"){return SdfScope((t18:SdfFrame)=>{
let v351=SdfKeep(t18,SdfMove(SdfGet(t15,0)));
let t19=SdfText("invalid-text");
let t20=SdfPack("err", [t19]);
SdfExit("return",0,t20);
return SdfUnit();
});}
return SdfFail();
}));
return SdfPack("ok", [t21]);
}));
return t22;
}));
});
});}
export function SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson(v353:SdfValue,v354:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v353=SdfKeep(entry,v353);
v354=SdfKeep(entry,v354);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t22=SdfKeep(t0,SdfScope((t1:SdfFrame)=>{
let t21=SdfKeep(t1,SdfScope((t2:SdfFrame)=>{
let t15=SdfKeep(t2,SdfScope((t3:SdfFrame)=>{
let t13=SdfKeep(t3,SdfScope((t4:SdfFrame)=>{
let t5=v353;
let t6=v354;
let t7=SdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212(t5,t6);
if(SdfTag(t7)=="ok"){return SdfScope((t8:SdfFrame)=>{
let v355=SdfKeep(t8,SdfMove(SdfGet(t7,0)));
let t9=v355;
return t9;
});}
if(SdfTag(t7)=="err"){return SdfScope((t10:SdfFrame)=>{
let v356=SdfKeep(t10,SdfMove(SdfGet(t7,0)));
let t11=v356;
let t12=SdfPack("err", [t11]);
SdfExit("return",0,t12);
return SdfUnit();
});}
return SdfFail();
}));
let t14=SdfN("18446744073709551615",64,false);
return SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t13,t14);
}));
if(SdfTag(t15)=="ok"){return SdfScope((t16:SdfFrame)=>{
let v357=SdfKeep(t16,SdfMove(SdfGet(t15,0)));
let t17=v357;
return t17;
});}
if(SdfTag(t15)=="err"){return SdfScope((t18:SdfFrame)=>{
let v358=SdfKeep(t18,SdfMove(SdfGet(t15,0)));
let t19=SdfText("invalid-text");
let t20=SdfPack("err", [t19]);
SdfExit("return",0,t20);
return SdfUnit();
});}
return SdfFail();
}));
return SdfPack("ok", [t21]);
}));
return t22;
}));
});
});}
export function SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(v360:SdfValue):SdfValue{return SdfFunction(()=>{
return SdfScope((entry:SdfFrame)=>{
v360=SdfKeep(entry,v360);
return SdfKeep(entry,SdfScope((t0:SdfFrame)=>{
let t1=v360;
console.log(t1.text);
return SdfUnit();
}));
});
});}
function SdfProjectionText(v:string):string{if(typeof v!=='string')throw new SdfTrap();for(let i=0;i<v.length;i++){const c=v.charCodeAt(i);if(c>=0xd800&&c<=0xdbff){const low=v.charCodeAt(++i);if(!(low>=0xdc00&&low<=0xdfff))throw new SdfTrap();}else if(c>=0xdc00&&c<=0xdfff)throw new SdfTrap();}return v;}
export interface MessageArg{readonly name:string;readonly value:string;}
export interface Message{readonly fallback:string;readonly key:SdfPresence<string>;readonly arguments:ReadonlyArray<MessageArg>;}
export interface Label{readonly location:SdfDepprovenance.Location;readonly message:SdfPresence<Message>;}
export interface TextEdit{readonly location:SdfDepprovenance.Location;readonly replacement:string;}
export interface SuggestedFix{readonly message:Message;readonly edits:ReadonlyArray<TextEdit>;}
export interface Diagnostic{readonly severity:string;readonly code:SdfPresence<string>;readonly message:Message;readonly primary:SdfPresence<SdfDepprovenance.Location>;readonly labels:ReadonlyArray<Label>;readonly notes:ReadonlyArray<Message>;readonly fixes:ReadonlyArray<SuggestedFix>;}
export interface DiagnosticSet{readonly diagnostics:ReadonlyArray<Diagnostic>;}
export interface SourceSnapshot{readonly source:string;readonly input:Uint8Array;}
function SdfTo0(v:undefined,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v!==undefined)throw new SdfTrap();return SdfUnit();}
function SdfFrom0(v:SdfValue,d=0):undefined{if(d>128)throw new SdfTrap();return undefined;}
function SdfTo1(v:string,d=0):SdfValue{if(d>128)throw new SdfTrap();if(typeof v!=='string')throw new SdfTrap();return SdfText(SdfProjectionText(v));}
function SdfFrom1(v:SdfValue,d=0):string{if(d>128)throw new SdfTrap();return SdfProjectionText(SdfObserve(()=>v));}
function SdfTo2(v:bigint,d=0):SdfValue{if(d>128)throw new SdfTrap();if(typeof v!=='bigint')throw new SdfTrap();return SdfN(v.toString(),64,false);}
function SdfFrom2(v:SdfValue,d=0):bigint{if(d>128)throw new SdfTrap();return BigInt(SdfObserve(()=>v));}
function SdfTo3(v:SdfPresence<string>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object'||(v.kind!=='none'&&v.kind!=='some'))throw new SdfTrap();return v.kind==='some'?SdfPack("some",[SdfTo1(v.value,d)]):SdfPack("none",[]);}
function SdfFrom3(v:SdfValue,d=0):SdfPresence<string>{if(d>128)throw new SdfTrap();return SdfTag(v)==='some'?{kind:'some',value:SdfFrom1(SdfGet(v,0),d)}:{kind:'none'};}
function SdfTo4(v:SdfPresence<Message>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object'||(v.kind!=='none'&&v.kind!=='some'))throw new SdfTrap();return v.kind==='some'?SdfPack("some",[SdfTo16(v.value,d)]):SdfPack("none",[]);}
function SdfFrom4(v:SdfValue,d=0):SdfPresence<Message>{if(d>128)throw new SdfTrap();return SdfTag(v)==='some'?{kind:'some',value:SdfFrom16(SdfGet(v,0),d)}:{kind:'none'};}
function SdfTo5(v:SdfPresence<SdfDepprovenance.TextRange>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object'||(v.kind!=='none'&&v.kind!=='some'))throw new SdfTrap();return v.kind==='some'?SdfPack("some",[SdfTo24(v.value,d)]):SdfPack("none",[]);}
function SdfFrom5(v:SdfValue,d=0):SdfPresence<SdfDepprovenance.TextRange>{if(d>128)throw new SdfTrap();return SdfTag(v)==='some'?{kind:'some',value:SdfFrom24(SdfGet(v,0),d)}:{kind:'none'};}
function SdfTo6(v:SdfPresence<SdfDepprovenance.Location>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object'||(v.kind!=='none'&&v.kind!=='some'))throw new SdfTrap();return v.kind==='some'?SdfPack("some",[SdfTo25(v.value,d)]):SdfPack("none",[]);}
function SdfFrom6(v:SdfValue,d=0):SdfPresence<SdfDepprovenance.Location>{if(d>128)throw new SdfTrap();return SdfTag(v)==='some'?{kind:'some',value:SdfFrom25(SdfGet(v,0),d)}:{kind:'none'};}
function SdfTo7(v:ReadonlyArray<MessageArg>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(!Array.isArray(v))throw new SdfTrap();return SdfPack('sequence',Array.from(v,x=>SdfTo15(x,d)));}
function SdfFrom7(v:SdfValue,d=0):ReadonlyArray<MessageArg>{if(d>128)throw new SdfTrap();return Array.from({length:Number(SdfObserve(()=>SdfLen(v)))},(_,i)=>SdfFrom15(SdfGet(v,i),d));}
function SdfTo8(v:ReadonlyArray<Message>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(!Array.isArray(v))throw new SdfTrap();return SdfPack('sequence',Array.from(v,x=>SdfTo16(x,d)));}
function SdfFrom8(v:SdfValue,d=0):ReadonlyArray<Message>{if(d>128)throw new SdfTrap();return Array.from({length:Number(SdfObserve(()=>SdfLen(v)))},(_,i)=>SdfFrom16(SdfGet(v,i),d));}
function SdfTo9(v:ReadonlyArray<Label>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(!Array.isArray(v))throw new SdfTrap();return SdfPack('sequence',Array.from(v,x=>SdfTo17(x,d)));}
function SdfFrom9(v:SdfValue,d=0):ReadonlyArray<Label>{if(d>128)throw new SdfTrap();return Array.from({length:Number(SdfObserve(()=>SdfLen(v)))},(_,i)=>SdfFrom17(SdfGet(v,i),d));}
function SdfTo10(v:ReadonlyArray<TextEdit>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(!Array.isArray(v))throw new SdfTrap();return SdfPack('sequence',Array.from(v,x=>SdfTo18(x,d)));}
function SdfFrom10(v:SdfValue,d=0):ReadonlyArray<TextEdit>{if(d>128)throw new SdfTrap();return Array.from({length:Number(SdfObserve(()=>SdfLen(v)))},(_,i)=>SdfFrom18(SdfGet(v,i),d));}
function SdfTo11(v:ReadonlyArray<SuggestedFix>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(!Array.isArray(v))throw new SdfTrap();return SdfPack('sequence',Array.from(v,x=>SdfTo19(x,d)));}
function SdfFrom11(v:SdfValue,d=0):ReadonlyArray<SuggestedFix>{if(d>128)throw new SdfTrap();return Array.from({length:Number(SdfObserve(()=>SdfLen(v)))},(_,i)=>SdfFrom19(SdfGet(v,i),d));}
function SdfTo12(v:ReadonlyArray<Diagnostic>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(!Array.isArray(v))throw new SdfTrap();return SdfPack('sequence',Array.from(v,x=>SdfTo20(x,d)));}
function SdfFrom12(v:SdfValue,d=0):ReadonlyArray<Diagnostic>{if(d>128)throw new SdfTrap();return Array.from({length:Number(SdfObserve(()=>SdfLen(v)))},(_,i)=>SdfFrom20(SdfGet(v,i),d));}
function SdfTo13(v:ReadonlyArray<SourceSnapshot>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(!Array.isArray(v))throw new SdfTrap();return SdfPack('sequence',Array.from(v,x=>SdfTo22(x,d)));}
function SdfFrom13(v:SdfValue,d=0):ReadonlyArray<SourceSnapshot>{if(d>128)throw new SdfTrap();return Array.from({length:Number(SdfObserve(()=>SdfLen(v)))},(_,i)=>SdfFrom22(SdfGet(v,i),d));}
function SdfTo14(v:SdfResult<string,string>,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object'||(v.kind!=='ok'&&v.kind!=='err'))throw new SdfTrap();return v.kind==='ok'?SdfPack("ok",[SdfTo1(v.value,d)]):SdfPack("err",[SdfTo1(v.error,d)]);}
function SdfFrom14(v:SdfValue,d=0):SdfResult<string,string>{if(d>128)throw new SdfTrap();return SdfTag(v)==='ok'?{kind:'ok',value:SdfFrom1(SdfGet(v,0),d)}:{kind:'err',error:SdfFrom1(SdfGet(v,0),d)};}
function SdfTo15(v:MessageArg,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",[SdfTo1(v.name,d),SdfTo1(v.value,d)]);}
function SdfFrom15(v:SdfValue,d=0):MessageArg{if(d>128)throw new SdfTrap();return {name:SdfFrom1(SdfGet(v,0),d),value:SdfFrom1(SdfGet(v,1),d)};}
function SdfTo16(v:Message,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message",[SdfTo1(v.fallback,d),SdfTo3(v.key,d),SdfTo7(v.arguments,d)]);}
function SdfFrom16(v:SdfValue,d=0):Message{if(d>128)throw new SdfTrap();return {fallback:SdfFrom1(SdfGet(v,0),d),key:SdfFrom3(SdfGet(v,1),d),arguments:SdfFrom7(SdfGet(v,2),d)};}
function SdfTo17(v:Label,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label",[SdfTo25(v.location,d),SdfTo4(v.message,d)]);}
function SdfFrom17(v:SdfValue,d=0):Label{if(d>128)throw new SdfTrap();return {location:SdfFrom25(SdfGet(v,0),d),message:SdfFrom4(SdfGet(v,1),d)};}
function SdfTo18(v:TextEdit,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit",[SdfTo25(v.location,d),SdfTo1(v.replacement,d)]);}
function SdfFrom18(v:SdfValue,d=0):TextEdit{if(d>128)throw new SdfTrap();return {location:SdfFrom25(SdfGet(v,0),d),replacement:SdfFrom1(SdfGet(v,1),d)};}
function SdfTo19(v:SuggestedFix,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix",[SdfTo16(v.message,d),SdfTo10(v.edits,d)]);}
function SdfFrom19(v:SdfValue,d=0):SuggestedFix{if(d>128)throw new SdfTrap();return {message:SdfFrom16(SdfGet(v,0),d),edits:SdfFrom10(SdfGet(v,1),d)};}
function SdfTo20(v:Diagnostic,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic",[SdfTo1(v.severity,d),SdfTo3(v.code,d),SdfTo16(v.message,d),SdfTo6(v.primary,d),SdfTo9(v.labels,d),SdfTo8(v.notes,d),SdfTo11(v.fixes,d)]);}
function SdfFrom20(v:SdfValue,d=0):Diagnostic{if(d>128)throw new SdfTrap();return {severity:SdfFrom1(SdfGet(v,0),d),code:SdfFrom3(SdfGet(v,1),d),message:SdfFrom16(SdfGet(v,2),d),primary:SdfFrom6(SdfGet(v,3),d),labels:SdfFrom9(SdfGet(v,4),d),notes:SdfFrom8(SdfGet(v,5),d),fixes:SdfFrom11(SdfGet(v,6),d)};}
function SdfTo21(v:DiagnosticSet,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet",[SdfTo12(v.diagnostics,d)]);}
function SdfFrom21(v:SdfValue,d=0):DiagnosticSet{if(d>128)throw new SdfTrap();return {diagnostics:SdfFrom12(SdfGet(v,0),d)};}
function SdfTo22(v:SourceSnapshot,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",[SdfTo1(v.source,d),SdfTo26(v.input,d)]);}
function SdfFrom22(v:SdfValue,d=0):SourceSnapshot{if(d>128)throw new SdfTrap();return {source:SdfFrom1(SdfGet(v,0),d),input:SdfFrom26(SdfGet(v,1),d)};}
function SdfTo23(v:SdfDepprovenance.Position,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",[SdfTo2(v.offset,d),SdfTo2(v.line,d),SdfTo2(v.column,d)]);}
function SdfFrom23(v:SdfValue,d=0):SdfDepprovenance.Position{if(d>128)throw new SdfTrap();return {offset:SdfFrom2(SdfGet(v,0),d),line:SdfFrom2(SdfGet(v,1),d),column:SdfFrom2(SdfGet(v,2),d)};}
function SdfTo24(v:SdfDepprovenance.TextRange,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",[SdfTo23(v.start,d),SdfTo23(v.end,d)]);}
function SdfFrom24(v:SdfValue,d=0):SdfDepprovenance.TextRange{if(d>128)throw new SdfTrap();return {start:SdfFrom23(SdfGet(v,0),d),end:SdfFrom23(SdfGet(v,1),d)};}
function SdfTo25(v:SdfDepprovenance.Location,d=0):SdfValue{if(d>128)throw new SdfTrap();if(v===null||typeof v!=='object')throw new SdfTrap();return SdfPack("SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location",[SdfTo1(v.source,d),SdfTo2(v.start,d),SdfTo2(v.end,d),SdfTo5(v.text,d),SdfTo26(v.bytes,d)]);}
function SdfFrom25(v:SdfValue,d=0):SdfDepprovenance.Location{if(d>128)throw new SdfTrap();return {source:SdfFrom1(SdfGet(v,0),d),start:SdfFrom2(SdfGet(v,1),d),end:SdfFrom2(SdfGet(v,2),d),text:SdfFrom5(SdfGet(v,3),d),bytes:SdfFrom26(SdfGet(v,4),d)};}
function SdfTo26(v:Uint8Array,d=0):SdfValue{if(d>128)throw new SdfTrap();if(!(v instanceof Uint8Array))throw new SdfTrap();return SdfNativeBytesImport(v);}
function SdfFrom26(v:SdfValue,d=0):Uint8Array{if(d>128)throw new SdfTrap();return SdfNativeBytesExport(v);}
export function makeDiagnostic(severity:string,code:SdfPresence<string>,message:Message,primary:SdfPresence<SdfDepprovenance.Location>,labels:ReadonlyArray<Label>,notes:ReadonlyArray<Message>,fixes:ReadonlyArray<SuggestedFix>):Diagnostic{let SdfArg0:SdfValue;SdfArg0=SdfTo1(severity);let SdfArg1:SdfValue;SdfArg1=SdfTo3(code);let SdfArg2:SdfValue;SdfArg2=SdfTo16(message);let SdfArg3:SdfValue;SdfArg3=SdfTo6(primary);let SdfArg4:SdfValue;SdfArg4=SdfTo9(labels);let SdfArg5:SdfValue;SdfArg5=SdfTo8(notes);let SdfArg6:SdfValue;SdfArg6=SdfTo11(fixes);const SdfResultValue=SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(SdfArg0,SdfArg1,SdfArg2,SdfArg3,SdfArg4,SdfArg5,SdfArg6);return SdfFrom20(SdfProjectCheck20(SdfResultValue));}
export function makeDiagnosticSet(diagnostics:ReadonlyArray<Diagnostic>):DiagnosticSet{let SdfArg0:SdfValue;SdfArg0=SdfTo12(diagnostics);const SdfResultValue=SdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(SdfArg0);return SdfFrom21(SdfProjectCheck21(SdfResultValue));}
export function makeLabel(location:SdfDepprovenance.Location,message:SdfPresence<Message>):Label{let SdfArg0:SdfValue;SdfArg0=SdfTo25(location);let SdfArg1:SdfValue;SdfArg1=SdfTo4(message);const SdfResultValue=SdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(SdfArg0,SdfArg1);return SdfFrom17(SdfProjectCheck17(SdfResultValue));}
export function makeMessage(fallback:string,key:SdfPresence<string>,messageArguments:ReadonlyArray<MessageArg>):Message{let SdfArg0:SdfValue;SdfArg0=SdfTo1(fallback);let SdfArg1:SdfValue;SdfArg1=SdfTo3(key);let SdfArg2:SdfValue;SdfArg2=SdfTo7(messageArguments);const SdfResultValue=SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage(SdfArg0,SdfArg1,SdfArg2);return SdfFrom16(SdfProjectCheck16(SdfResultValue));}
export function makeMessageArg(name:string,value:string):MessageArg{let SdfArg0:SdfValue;SdfArg0=SdfTo1(name);let SdfArg1:SdfValue;SdfArg1=SdfTo1(value);const SdfResultValue=SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArg(SdfArg0,SdfArg1);return SdfFrom15(SdfProjectCheck15(SdfResultValue));}
export function makeSourceSnapshot(source:string,input:Uint8Array):SourceSnapshot{let SdfArg0:SdfValue;SdfArg0=SdfTo1(source);let SdfArg1:SdfValue;SdfArg1=SdfTo26(input);const SdfResultValue=SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot(SdfArg0,SdfArg1);return SdfFrom22(SdfProjectCheck22(SdfResultValue));}
export function makeSuggestedFix(message:Message,edits:ReadonlyArray<TextEdit>):SuggestedFix{let SdfArg0:SdfValue;SdfArg0=SdfTo16(message);let SdfArg1:SdfValue;SdfArg1=SdfTo10(edits);const SdfResultValue=SdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(SdfArg0,SdfArg1);return SdfFrom19(SdfProjectCheck19(SdfResultValue));}
export function makeTextEdit(location:SdfDepprovenance.Location,replacement:string):TextEdit{let SdfArg0:SdfValue;SdfArg0=SdfTo25(location);let SdfArg1:SdfValue;SdfArg1=SdfTo1(replacement);const SdfResultValue=SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(SdfArg0,SdfArg1);return SdfFrom18(SdfProjectCheck18(SdfResultValue));}
export function renderHuman(diagnostics:DiagnosticSet,snapshots:ReadonlyArray<SourceSnapshot>):SdfResult<string,string>{let SdfArg0:SdfValue;SdfArg0=SdfTo21(diagnostics);let SdfArg1:SdfValue;SdfArg1=SdfTo13(snapshots);const SdfResultValue=SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman(SdfArg0,SdfArg1);return SdfFrom14(SdfProjectCheck14(SdfResultValue));}
export function renderJson(diagnostics:DiagnosticSet,snapshots:ReadonlyArray<SourceSnapshot>):SdfResult<string,string>{let SdfArg0:SdfValue;SdfArg0=SdfTo21(diagnostics);let SdfArg1:SdfValue;SdfArg1=SdfTo13(snapshots);const SdfResultValue=SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson(SdfArg0,SdfArg1);return SdfFrom14(SdfProjectCheck14(SdfResultValue));}
export function writeConsole(text:string):undefined{let SdfArg0:SdfValue;SdfArg0=SdfTo1(text);const SdfResultValue=SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(SdfArg0);return SdfFrom0(SdfProjectCheck0(SdfResultValue));}

function SdfBtSnapshot(source:SdfValue, maximum:SdfValue):SdfValue {
  const n=SdfByteLength(source);
  if(n>maximum.n)return SdfPack("err",[SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(SdfN(String(n),64,false),maximum)]);
  return SdfPack("ok",[SdfDetach(source)]);
}
function SdfBtDecode(source:SdfValue, maximum:SdfValue):SdfValue {
  const length=SdfByteLength(source);
  if(length>maximum.n)return SdfPack("err",[SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(SdfN(String(length),64,false),maximum)]);
  const n=Number(length), chars:string[]=[];
  for(let i=0;i<n;){
    const start=i, a=SdfReadByte(source,i++);
    let width=0, scalar=a, low=0x80, high=0xbf;
    if(a<0x80)width=0;
    else if(a>=0xc2&&a<=0xdf){width=1;scalar=a&31;}
    else if(a>=0xe0&&a<=0xef){width=2;scalar=a&15;if(a===0xe0)low=0xa0;if(a===0xed)high=0x9f;}
    else if(a>=0xf0&&a<=0xf4){width=3;scalar=a&7;if(a===0xf0)low=0x90;if(a===0xf4)high=0x8f;}
    else return SdfPack("err",[SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfN(String(start),64,false))]);
    if(i+width>n)return SdfPack("err",[SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfN(String(start),64,false))]);
    for(let j=0;j<width;j++){
      const next=SdfReadByte(source,i++);
      if(next<(j===0?low:0x80)||next>(j===0?high:0xbf))return SdfPack("err",[SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(SdfN(String(start),64,false))]);
      scalar=(scalar<<6)|(next&63);
    }
    chars.push(String.fromCodePoint(scalar));
  }
  return SdfPack("ok",[SdfText(chars.join(""))]);
}
function SdfBtEncode(source:SdfValue, maximum:SdfValue):SdfValue {
  let length=0n;
  for(const char of source.text){const c=char.codePointAt(0)!;if(c>=0xd800&&c<=0xdfff)return SdfFail();length+=BigInt(c<0x80?1:c<0x800?2:c<0x10000?3:4);}
  if(length>maximum.n)return SdfPack("err",[SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(SdfN(String(length),64,false),maximum)]);
  let bytes:Uint8Array;
  try { bytes=new Uint8Array(Number(length)); } catch { return SdfFail(); }
  let index=0;
  const put=(n:number)=>{bytes[index++]=n;};
  for(const char of source.text){const c=char.codePointAt(0)!;
    if(c<0x80)put(c);else if(c<0x800){put(0xc0|(c>>6));put(0x80|(c&63));}
    else if(c<0x10000){put(0xe0|(c>>12));put(0x80|((c>>6)&63));put(0x80|(c&63));}
    else{put(0xf0|(c>>18));put(0x80|((c>>12)&63));put(0x80|((c>>6)&63));put(0x80|(c&63));}
  }
  return SdfPack("ok",[new SdfValue("bytes",0n,0,false,"",[],new SdfCell(bytes),0n,0,bytes.length)]);
}
