package core_diag
import "fmt"
import . "github.com/system-design-foundry/provenance/dist/go/builder-runtime"
import SdfDepprovenance "github.com/system-design-foundry/provenance/dist/go/builder"
import SdfProjectionFmt "fmt"
import SdfProjectionBig "math/big"
const SdfArtifactABI = 1
var _ = SdfUnit
var _ = fmt.Println
var _ = SdfDepprovenance.SdfArtifactABI

func sdfOption0Box(v SdfPresence[string])*SdfValue{if v.Present{return SdfPack("some",[]*SdfValue{SdfTextChecked(v.Value)})};return SdfPack("none",[]*SdfValue{})}
func sdfOption0Unbox(v *SdfValue)SdfPresence[string]{if v==nil{panic(SdfTrap{})};switch SdfTag(v){case "some":SdfCheckShape(v,"some",1,0,false);return SdfPresence[string]{Present:true,Value:func()string{x:=SdfGet(v,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}()};case "none":SdfCheckShape(v,"none",0,0,false);return SdfPresence[string]{};default:panic(SdfTrap{})}}
func sdfOption1Box(v SdfPresence[sdfRecord1])*SdfValue{if v.Present{return SdfPack("some",[]*SdfValue{sdfRecord1Box(v.Value)})};return SdfPack("none",[]*SdfValue{})}
func sdfOption1Unbox(v *SdfValue)SdfPresence[sdfRecord1]{if v==nil{panic(SdfTrap{})};switch SdfTag(v){case "some":SdfCheckShape(v,"some",1,0,false);return SdfPresence[sdfRecord1]{Present:true,Value:sdfRecord1Unbox(SdfGet(v,0))};case "none":SdfCheckShape(v,"none",0,0,false);return SdfPresence[sdfRecord1]{};default:panic(SdfTrap{})}}
func sdfOption2Box(v SdfPresence[sdfRecord3])*SdfValue{if v.Present{return SdfPack("some",[]*SdfValue{sdfRecord3Box(v.Value)})};return SdfPack("none",[]*SdfValue{})}
func sdfOption2Unbox(v *SdfValue)SdfPresence[sdfRecord3]{if v==nil{panic(SdfTrap{})};switch SdfTag(v){case "some":SdfCheckShape(v,"some",1,0,false);return SdfPresence[sdfRecord3]{Present:true,Value:sdfRecord3Unbox(SdfGet(v,0))};case "none":SdfCheckShape(v,"none",0,0,false);return SdfPresence[sdfRecord3]{};default:panic(SdfTrap{})}}
func sdfOption3Box(v SdfPresence[sdfRecord4])*SdfValue{if v.Present{return SdfPack("some",[]*SdfValue{sdfRecord4Box(v.Value)})};return SdfPack("none",[]*SdfValue{})}
func sdfOption3Unbox(v *SdfValue)SdfPresence[sdfRecord4]{if v==nil{panic(SdfTrap{})};switch SdfTag(v){case "some":SdfCheckShape(v,"some",1,0,false);return SdfPresence[sdfRecord4]{Present:true,Value:sdfRecord4Unbox(SdfGet(v,0))};case "none":SdfCheckShape(v,"none",0,0,false);return SdfPresence[sdfRecord4]{};default:panic(SdfTrap{})}}
type sdfRecord10 struct{F0 uint64;F1 uint64;}
func sdfRecord10Box(v sdfRecord10)*SdfValue{return SdfPack("SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit",[]*SdfValue{SdfFromUnsigned(uint64(v.F0),64),SdfFromUnsigned(uint64(v.F1),64)})}
func sdfRecord10Unbox(v *SdfValue)sdfRecord10{SdfCheckShape(v,"SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit",2,0,false);return sdfRecord10{F0:func()uint64{x:=SdfGet(v,0);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),F1:func()uint64{x:=SdfGet(v,1);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),}}
type sdfRecord11 struct{F0 uint64;}
func sdfRecord11Box(v sdfRecord11)*SdfValue{return SdfPack("SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset",[]*SdfValue{SdfFromUnsigned(uint64(v.F0),64)})}
func sdfRecord11Unbox(v *SdfValue)sdfRecord11{SdfCheckShape(v,"SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset",1,0,false);return sdfRecord11{F0:func()uint64{x:=SdfGet(v,0);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),}}
type sdfRecord0 struct{F0 string;F1 string;}
func sdfRecord0Box(v sdfRecord0)*SdfValue{return SdfPack("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",[]*SdfValue{SdfTextChecked(v.F0),SdfTextChecked(v.F1)})}
func sdfRecord0Unbox(v *SdfValue)sdfRecord0{SdfCheckShape(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",2,0,false);return sdfRecord0{F0:func()string{x:=SdfGet(v,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),F1:func()string{x:=SdfGet(v,1);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),}}
type sdfRecord1 struct{F0 string;F1 SdfPresence[string];F2 []sdfRecord0;}
func sdfRecord1Box(v sdfRecord1)*SdfValue{return SdfPack("SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message",[]*SdfValue{SdfTextChecked(v.F0),sdfOption0Box(v.F1),sdfSequence0Box(v.F2)})}
func sdfRecord1Unbox(v *SdfValue)sdfRecord1{SdfCheckShape(v,"SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message",3,0,false);return sdfRecord1{F0:func()string{x:=SdfGet(v,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),F1:sdfOption0Unbox(SdfGet(v,1)),F2:sdfSequence0Unbox(SdfGet(v,2)),}}
type sdfRecord5 struct{F0 sdfRecord4;F1 SdfPresence[sdfRecord1];}
func sdfRecord5Box(v sdfRecord5)*SdfValue{return SdfPack("SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label",[]*SdfValue{sdfRecord4Box(v.F0),sdfOption1Box(v.F1)})}
func sdfRecord5Unbox(v *SdfValue)sdfRecord5{SdfCheckShape(v,"SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label",2,0,false);return sdfRecord5{F0:sdfRecord4Unbox(SdfGet(v,0)),F1:sdfOption1Unbox(SdfGet(v,1)),}}
type sdfRecord6 struct{F0 sdfRecord4;F1 string;}
func sdfRecord6Box(v sdfRecord6)*SdfValue{return SdfPack("SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit",[]*SdfValue{sdfRecord4Box(v.F0),SdfTextChecked(v.F1)})}
func sdfRecord6Unbox(v *SdfValue)sdfRecord6{SdfCheckShape(v,"SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit",2,0,false);return sdfRecord6{F0:sdfRecord4Unbox(SdfGet(v,0)),F1:func()string{x:=SdfGet(v,1);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),}}
type sdfRecord7 struct{F0 sdfRecord1;F1 []sdfRecord6;}
func sdfRecord7Box(v sdfRecord7)*SdfValue{return SdfPack("SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix",[]*SdfValue{sdfRecord1Box(v.F0),sdfSequence3Box(v.F1)})}
func sdfRecord7Unbox(v *SdfValue)sdfRecord7{SdfCheckShape(v,"SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix",2,0,false);return sdfRecord7{F0:sdfRecord1Unbox(SdfGet(v,0)),F1:sdfSequence3Unbox(SdfGet(v,1)),}}
type sdfRecord8 struct{F0 string;F1 SdfPresence[string];F2 sdfRecord1;F3 SdfPresence[sdfRecord4];F4 []sdfRecord5;F5 []sdfRecord1;F6 []sdfRecord7;}
func sdfRecord8Box(v sdfRecord8)*SdfValue{return SdfPack("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic",[]*SdfValue{SdfTextChecked(v.F0),sdfOption0Box(v.F1),sdfRecord1Box(v.F2),sdfOption3Box(v.F3),sdfSequence2Box(v.F4),sdfSequence1Box(v.F5),sdfSequence4Box(v.F6)})}
func sdfRecord8Unbox(v *SdfValue)sdfRecord8{SdfCheckShape(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic",7,0,false);return sdfRecord8{F0:func()string{x:=SdfGet(v,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),F1:sdfOption0Unbox(SdfGet(v,1)),F2:sdfRecord1Unbox(SdfGet(v,2)),F3:sdfOption3Unbox(SdfGet(v,3)),F4:sdfSequence2Unbox(SdfGet(v,4)),F5:sdfSequence1Unbox(SdfGet(v,5)),F6:sdfSequence4Unbox(SdfGet(v,6)),}}
type sdfRecord12 struct{F0 []sdfRecord8;}
func sdfRecord12Box(v sdfRecord12)*SdfValue{return SdfPack("SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet",[]*SdfValue{sdfSequence5Box(v.F0)})}
func sdfRecord12Unbox(v *SdfValue)sdfRecord12{SdfCheckShape(v,"SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet",1,0,false);return sdfRecord12{F0:sdfSequence5Unbox(SdfGet(v,0)),}}
type sdfRecord9 struct{F0 string;F1 SdfNativeBytes;}
func sdfRecord9Box(v sdfRecord9)*SdfValue{return SdfPack("SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",[]*SdfValue{SdfTextChecked(v.F0),v.F1.Box()})}
func sdfRecord9Unbox(v *SdfValue)sdfRecord9{SdfCheckShape(v,"SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",2,0,false);return sdfRecord9{F0:func()string{x:=SdfGet(v,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),F1:SdfNativeBytesUnbox(SdfGet(v,1)),}}
type sdfRecord13 struct{F0 sdfRecord4;F1 SdfPresence[sdfRecord4];}
func sdfRecord13Box(v sdfRecord13)*SdfValue{return SdfPack("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72",[]*SdfValue{sdfRecord4Box(v.F0),sdfOption3Box(v.F1)})}
func sdfRecord13Unbox(v *SdfValue)sdfRecord13{SdfCheckShape(v,"SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72",2,0,false);return sdfRecord13{F0:sdfRecord4Unbox(SdfGet(v,0)),F1:sdfOption3Unbox(SdfGet(v,1)),}}
type sdfRecord2 struct{F0 uint64;F1 uint64;F2 uint64;}
func sdfRecord2Box(v sdfRecord2)*SdfValue{return SdfPack("SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",[]*SdfValue{SdfFromUnsigned(uint64(v.F0),64),SdfFromUnsigned(uint64(v.F1),64),SdfFromUnsigned(uint64(v.F2),64)})}
func sdfRecord2Unbox(v *SdfValue)sdfRecord2{SdfCheckShape(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",3,0,false);return sdfRecord2{F0:func()uint64{x:=SdfGet(v,0);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),F1:func()uint64{x:=SdfGet(v,1);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),F2:func()uint64{x:=SdfGet(v,2);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),}}
type sdfRecord3 struct{F0 sdfRecord2;F1 sdfRecord2;}
func sdfRecord3Box(v sdfRecord3)*SdfValue{return SdfPack("SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",[]*SdfValue{sdfRecord2Box(v.F0),sdfRecord2Box(v.F1)})}
func sdfRecord3Unbox(v *SdfValue)sdfRecord3{SdfCheckShape(v,"SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",2,0,false);return sdfRecord3{F0:sdfRecord2Unbox(SdfGet(v,0)),F1:sdfRecord2Unbox(SdfGet(v,1)),}}
type sdfRecord4 struct{F0 string;F1 uint64;F2 uint64;F3 SdfPresence[sdfRecord3];F4 SdfNativeBytes;}
func sdfRecord4Box(v sdfRecord4)*SdfValue{return SdfPack("SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location",[]*SdfValue{SdfTextChecked(v.F0),SdfFromUnsigned(uint64(v.F1),64),SdfFromUnsigned(uint64(v.F2),64),sdfOption2Box(v.F3),v.F4.Box()})}
func sdfRecord4Unbox(v *SdfValue)sdfRecord4{SdfCheckShape(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location",5,0,false);return sdfRecord4{F0:func()string{x:=SdfGet(v,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),F1:func()uint64{x:=SdfGet(v,1);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),F2:func()uint64{x:=SdfGet(v,2);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),F3:sdfOption2Unbox(SdfGet(v,3)),F4:SdfNativeBytesUnbox(SdfGet(v,4)),}}
type sdfRecord14 struct{F0 string;F1 uint64;}
func sdfRecord14Box(v sdfRecord14)*SdfValue{return SdfPack("SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string",[]*SdfValue{SdfTextChecked(v.F0),SdfFromUnsigned(uint64(v.F1),64)})}
func sdfRecord14Unbox(v *SdfValue)sdfRecord14{SdfCheckShape(v,"SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string",2,0,false);return sdfRecord14{F0:func()string{x:=SdfGet(v,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),F1:func()uint64{x:=SdfGet(v,1);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),}}
type sdfRecord15 struct{F0 SdfNativeBytes;F1 uint64;}
func sdfRecord15Box(v sdfRecord15)*SdfValue{return SdfPack("SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes",[]*SdfValue{v.F0.Box(),SdfFromUnsigned(uint64(v.F1),64)})}
func sdfRecord15Unbox(v *SdfValue)sdfRecord15{SdfCheckShape(v,"SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes",2,0,false);return sdfRecord15{F0:SdfNativeBytesUnbox(SdfGet(v,0)),F1:func()uint64{x:=SdfGet(v,1);SdfCheckShape(x,"int",0,64,false);return uint64(SdfNativeU(SdfUnsigned(x),64))}(),}}
func sdfSequence0Box(v []sdfRecord0)*SdfValue{a:=make([]*SdfValue,len(v));for i,x:=range v{a[i]=sdfRecord0Box(x)};return SdfPack("sequence",a)}
func sdfSequence0Unbox(v *SdfValue)[]sdfRecord0{SdfCheckShape(v,"sequence",-1,0,false);a:=make([]sdfRecord0,int(SdfSequenceLength(v)));for i:=range a{a[i]=sdfRecord0Unbox(SdfGet(v,i))};return a}
func sdfSequence1Box(v []sdfRecord1)*SdfValue{a:=make([]*SdfValue,len(v));for i,x:=range v{a[i]=sdfRecord1Box(x)};return SdfPack("sequence",a)}
func sdfSequence1Unbox(v *SdfValue)[]sdfRecord1{SdfCheckShape(v,"sequence",-1,0,false);a:=make([]sdfRecord1,int(SdfSequenceLength(v)));for i:=range a{a[i]=sdfRecord1Unbox(SdfGet(v,i))};return a}
func sdfSequence2Box(v []sdfRecord5)*SdfValue{a:=make([]*SdfValue,len(v));for i,x:=range v{a[i]=sdfRecord5Box(x)};return SdfPack("sequence",a)}
func sdfSequence2Unbox(v *SdfValue)[]sdfRecord5{SdfCheckShape(v,"sequence",-1,0,false);a:=make([]sdfRecord5,int(SdfSequenceLength(v)));for i:=range a{a[i]=sdfRecord5Unbox(SdfGet(v,i))};return a}
func sdfSequence3Box(v []sdfRecord6)*SdfValue{a:=make([]*SdfValue,len(v));for i,x:=range v{a[i]=sdfRecord6Box(x)};return SdfPack("sequence",a)}
func sdfSequence3Unbox(v *SdfValue)[]sdfRecord6{SdfCheckShape(v,"sequence",-1,0,false);a:=make([]sdfRecord6,int(SdfSequenceLength(v)));for i:=range a{a[i]=sdfRecord6Unbox(SdfGet(v,i))};return a}
func sdfSequence4Box(v []sdfRecord7)*SdfValue{a:=make([]*SdfValue,len(v));for i,x:=range v{a[i]=sdfRecord7Box(x)};return SdfPack("sequence",a)}
func sdfSequence4Unbox(v *SdfValue)[]sdfRecord7{SdfCheckShape(v,"sequence",-1,0,false);a:=make([]sdfRecord7,int(SdfSequenceLength(v)));for i:=range a{a[i]=sdfRecord7Unbox(SdfGet(v,i))};return a}
func sdfSequence5Box(v []sdfRecord8)*SdfValue{a:=make([]*SdfValue,len(v));for i,x:=range v{a[i]=sdfRecord8Box(x)};return SdfPack("sequence",a)}
func sdfSequence5Unbox(v *SdfValue)[]sdfRecord8{SdfCheckShape(v,"sequence",-1,0,false);a:=make([]sdfRecord8,int(SdfSequenceLength(v)));for i:=range a{a[i]=sdfRecord8Unbox(SdfGet(v,i))};return a}
func sdfSequence6Box(v []sdfRecord9)*SdfValue{a:=make([]*SdfValue,len(v));for i,x:=range v{a[i]=sdfRecord9Box(x)};return SdfPack("sequence",a)}
func sdfSequence6Unbox(v *SdfValue)[]sdfRecord9{SdfCheckShape(v,"sequence",-1,0,false);a:=make([]sdfRecord9,int(SdfSequenceLength(v)));for i:=range a{a[i]=sdfRecord9Unbox(SdfGet(v,i))};return a}

func SdfShape(t int,v *SdfValue)SdfLayout {switch t {case 0:if SdfTag(v)=="unit"{return SdfShapeCheck(v,"unit",false,[]int{},false,0,false);}
SdfFail();case 1:if SdfTag(v)=="bool"{return SdfShapeCheck(v,"bool",false,[]int{},false,0,false);}
SdfFail();case 2:if SdfTag(v)=="string"{return SdfShapeCheck(v,"string",false,[]int{},false,0,false);}
SdfFail();case 3:if SdfTag(v)=="int"{return SdfShapeCheck(v,"int",false,[]int{},false,8,false);}
SdfFail();case 4:if SdfTag(v)=="int"{return SdfShapeCheck(v,"int",false,[]int{},false,64,false);}
SdfFail();case 5:if SdfTag(v)=="none"{return SdfShapeCheck(v,"none",false,[]int{},false,0,false);}
if SdfTag(v)=="some"{return SdfShapeCheck(v,"some",false,[]int{2},false,0,false);}
SdfFail();case 6:if SdfTag(v)=="none"{return SdfShapeCheck(v,"none",false,[]int{},false,0,false);}
if SdfTag(v)=="some"{return SdfShapeCheck(v,"some",false,[]int{32},false,0,false);}
SdfFail();case 7:if SdfTag(v)=="none"{return SdfShapeCheck(v,"none",false,[]int{},false,0,false);}
if SdfTag(v)=="some"{return SdfShapeCheck(v,"some",false,[]int{41},false,0,false);}
SdfFail();case 8:if SdfTag(v)=="none"{return SdfShapeCheck(v,"none",false,[]int{},false,0,false);}
if SdfTag(v)=="some"{return SdfShapeCheck(v,"some",false,[]int{42},false,0,false);}
SdfFail();case 9:if SdfTag(v)=="sequence"{return SdfShapeCheck(v,"sequence",false,[]int{31},true,0,false);}
SdfFail();case 10:if SdfTag(v)=="sequence"{return SdfShapeCheck(v,"sequence",false,[]int{32},true,0,false);}
SdfFail();case 11:if SdfTag(v)=="sequence"{return SdfShapeCheck(v,"sequence",false,[]int{33},true,0,false);}
SdfFail();case 12:if SdfTag(v)=="sequence"{return SdfShapeCheck(v,"sequence",false,[]int{34},true,0,false);}
SdfFail();case 13:if SdfTag(v)=="sequence"{return SdfShapeCheck(v,"sequence",false,[]int{35},true,0,false);}
SdfFail();case 14:if SdfTag(v)=="sequence"{return SdfShapeCheck(v,"sequence",false,[]int{36},true,0,false);}
SdfFail();case 15:if SdfTag(v)=="sequence"{return SdfShapeCheck(v,"sequence",false,[]int{38},true,0,false);}
SdfFail();case 16:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{2},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{2},false,0,false);}
SdfFail();case 17:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{2},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{29},false,0,false);}
SdfFail();case 18:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{39},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{2},false,0,false);}
SdfFail();case 19:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{40},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{2},false,0,false);}
SdfFail();case 20:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{42},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{2},false,0,false);}
SdfFail();case 21:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{43},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{30},false,0,false);}
SdfFail();case 22:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{44},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{30},false,0,false);}
SdfFail();case 23:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{45},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{2},false,0,false);}
SdfFail();case 24:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{45},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{27},false,0,false);}
SdfFail();case 25:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{45},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{29},false,0,false);}
SdfFail();case 26:if SdfTag(v)=="ok"{return SdfShapeCheck(v,"ok",false,[]int{45},false,0,false);}
if SdfTag(v)=="err"{return SdfShapeCheck(v,"err",false,[]int{30},false,0,false);}
SdfFail();case 27:if SdfTag(v)=="SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit"{return SdfShapeCheck(v,"SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit",false,[]int{4,4},false,0,false);}
SdfFail();case 28:if SdfTag(v)=="SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset"{return SdfShapeCheck(v,"SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset",false,[]int{4},false,0,false);}
SdfFail();case 29:if SdfTag(v)=="MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit"{return SdfShapeCheck(v,"MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit",false,[]int{27},false,0,false);}
if SdfTag(v)=="MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8"{return SdfShapeCheck(v,"MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8",false,[]int{28},false,0,false);}
SdfFail();case 30:if SdfTag(v)=="MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator"{return SdfShapeCheck(v,"MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator",false,[]int{28},false,0,false);}
if SdfTag(v)=="MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul"{return SdfShapeCheck(v,"MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul",false,[]int{28},false,0,false);}
if SdfTag(v)=="MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text"{return SdfShapeCheck(v,"MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text",false,[]int{29},false,0,false);}
if SdfTag(v)=="MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit"{return SdfShapeCheck(v,"MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit",false,[]int{27},false,0,false);}
SdfFail();case 31:if SdfTag(v)=="SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg"{return SdfShapeCheck(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",false,[]int{2,2},false,0,false);}
SdfFail();case 32:if SdfTag(v)=="SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message"{return SdfShapeCheck(v,"SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message",false,[]int{2,5,9},false,0,false);}
SdfFail();case 33:if SdfTag(v)=="SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label"{return SdfShapeCheck(v,"SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label",false,[]int{42,6},false,0,false);}
SdfFail();case 34:if SdfTag(v)=="SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit"{return SdfShapeCheck(v,"SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit",false,[]int{42,2},false,0,false);}
SdfFail();case 35:if SdfTag(v)=="SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix"{return SdfShapeCheck(v,"SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix",false,[]int{32,12},false,0,false);}
SdfFail();case 36:if SdfTag(v)=="SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic"{return SdfShapeCheck(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic",false,[]int{2,5,32,8,11,10,13},false,0,false);}
SdfFail();case 37:if SdfTag(v)=="SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet"{return SdfShapeCheck(v,"SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet",false,[]int{14},false,0,false);}
SdfFail();case 38:if SdfTag(v)=="SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot"{return SdfShapeCheck(v,"SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",false,[]int{2,45},false,0,false);}
SdfFail();case 39:if SdfTag(v)=="SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72"{return SdfShapeCheck(v,"SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72",false,[]int{42,8},false,0,false);}
SdfFail();case 40:if SdfTag(v)=="SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position"{return SdfShapeCheck(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",false,[]int{4,4,4},false,0,false);}
SdfFail();case 41:if SdfTag(v)=="SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange"{return SdfShapeCheck(v,"SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",false,[]int{40,40},false,0,false);}
SdfFail();case 42:if SdfTag(v)=="SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location"{return SdfShapeCheck(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location",false,[]int{2,4,4,7,45},false,0,false);}
SdfFail();case 43:if SdfTag(v)=="SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string"{return SdfShapeCheck(v,"SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult6_string",false,[]int{2,4},false,0,false);}
SdfFail();case 44:if SdfTag(v)=="SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes"{return SdfShapeCheck(v,"SdfTA2_42_E3_17_sdf_2ebyte_5ftext1_113_CStringResult5_bytes",false,[]int{45,4},false,0,false);}
SdfFail();case 45:if SdfTag(v)=="bytes"{return SdfShapeCheck(v,"bytes",false,[]int{},false,0,false);}
SdfFail();case 46:SdfFail();case 47:if SdfTag(v)=="owner"{return SdfShapeCheck(v,"owner",false,[]int{},false,0,false);}
SdfFail();};SdfFail();return SdfLayout{};}
func SdfProjectCheck0(v *SdfValue)*SdfValue{return SdfValidate(v,0,uint64(128),SdfShape)}
func SdfProjectCheck1(v *SdfValue)*SdfValue{return SdfValidate(v,2,uint64(128),SdfShape)}
func SdfProjectCheck2(v *SdfValue)*SdfValue{return SdfValidate(v,4,uint64(128),SdfShape)}
func SdfProjectCheck3(v *SdfValue)*SdfValue{return SdfValidate(v,5,uint64(128),SdfShape)}
func SdfProjectCheck4(v *SdfValue)*SdfValue{return SdfValidate(v,6,uint64(128),SdfShape)}
func SdfProjectCheck5(v *SdfValue)*SdfValue{return SdfValidate(v,7,uint64(128),SdfShape)}
func SdfProjectCheck6(v *SdfValue)*SdfValue{return SdfValidate(v,8,uint64(128),SdfShape)}
func SdfProjectCheck7(v *SdfValue)*SdfValue{return SdfValidate(v,9,uint64(128),SdfShape)}
func SdfProjectCheck8(v *SdfValue)*SdfValue{return SdfValidate(v,10,uint64(128),SdfShape)}
func SdfProjectCheck9(v *SdfValue)*SdfValue{return SdfValidate(v,11,uint64(128),SdfShape)}
func SdfProjectCheck10(v *SdfValue)*SdfValue{return SdfValidate(v,12,uint64(128),SdfShape)}
func SdfProjectCheck11(v *SdfValue)*SdfValue{return SdfValidate(v,13,uint64(128),SdfShape)}
func SdfProjectCheck12(v *SdfValue)*SdfValue{return SdfValidate(v,14,uint64(128),SdfShape)}
func SdfProjectCheck13(v *SdfValue)*SdfValue{return SdfValidate(v,15,uint64(128),SdfShape)}
func SdfProjectCheck14(v *SdfValue)*SdfValue{return SdfValidate(v,16,uint64(128),SdfShape)}
func SdfProjectCheck15(v *SdfValue)*SdfValue{return SdfValidate(v,31,uint64(128),SdfShape)}
func SdfProjectCheck16(v *SdfValue)*SdfValue{return SdfValidate(v,32,uint64(128),SdfShape)}
func SdfProjectCheck17(v *SdfValue)*SdfValue{return SdfValidate(v,33,uint64(128),SdfShape)}
func SdfProjectCheck18(v *SdfValue)*SdfValue{return SdfValidate(v,34,uint64(128),SdfShape)}
func SdfProjectCheck19(v *SdfValue)*SdfValue{return SdfValidate(v,35,uint64(128),SdfShape)}
func SdfProjectCheck20(v *SdfValue)*SdfValue{return SdfValidate(v,36,uint64(128),SdfShape)}
func SdfProjectCheck21(v *SdfValue)*SdfValue{return SdfValidate(v,37,uint64(128),SdfShape)}
func SdfProjectCheck22(v *SdfValue)*SdfValue{return SdfValidate(v,38,uint64(128),SdfShape)}
func SdfProjectCheck23(v *SdfValue)*SdfValue{return SdfValidate(v,40,uint64(128),SdfShape)}
func SdfProjectCheck24(v *SdfValue)*SdfValue{return SdfValidate(v,41,uint64(128),SdfShape)}
func SdfProjectCheck25(v *SdfValue)*SdfValue{return SdfValidate(v,42,uint64(128),SdfShape)}
func SdfProjectCheck26(v *SdfValue)*SdfValue{return SdfValidate(v,45,uint64(128),SdfShape)}
func SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(v18 *SdfValue,v19 *SdfValue) *SdfValue { return sdfRecord10Box(sdfNativeSdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(uint64(SdfNativeU(SdfUnsigned(v18),64)),uint64(SdfNativeU(SdfUnsigned(v19),64)))) }
func sdfNativeSdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_byte_5flimit(g18 uint64,g19 uint64) sdfRecord10 {
// checked non-owning Go native execution
t0:=g18;_=t0;
t1:=g19;_=t1;
t2:=sdfRecord10{t0,t1};_=t2;
return t2;
panic(SdfTrap{})
}
func SdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(v21 *SdfValue,v22 *SdfValue) *SdfValue { return sdfNativeSdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(uint64(SdfNativeU(SdfUnsigned(v21),64)),uint64(SdfNativeU(SdfUnsigned(v22),64))) }
func sdfNativeSdfFF1_41_E3_17_sdf_2ebyte_5ftext1_112_text_5flimit(g21 uint64,g22 uint64) *SdfValue {
// checked non-owning Go native execution
t0:=g21;_=t0;
t1:=g22;_=t1;
t2:=sdfRecord10{t0,t1};_=t2;
t3:=sdfRecord10Box(t2);_=t3;
t4:=SdfPack("MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure5_Limit",[]*SdfValue{t3});_=t4;
return t4;
panic(SdfTrap{})
}
func SdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(v24 *SdfValue) *SdfValue { return sdfNativeSdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(uint64(SdfNativeU(SdfUnsigned(v24),64))) }
func sdfNativeSdfFF1_43_E3_17_sdf_2ebyte_5ftext1_114_invalid_5futf8(g24 uint64) *SdfValue {
// checked non-owning Go native execution
t0:=g24;_=t0;
t1:=sdfRecord11{t0};_=t1;
t2:=sdfRecord11Box(t1);_=t2;
t3:=SdfPack("MM2_40_E3_17_sdf_2ebyte_5ftext1_111_TextFailure11_InvalidUtf8",[]*SdfValue{t2});_=t3;
return t3;
panic(SdfTrap{})
}
func SdfFF1_36_E3_17_sdf_2ebyte_5ftext1_18_snapshot(v25 *SdfValue,v26 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v25=SdfKeep(entry,v25);
v26=SdfKeep(entry,v26);
return SdfKeep(entry,SdfNative([]*SdfValue{v25,v26},[]int{2,0},func(a []*SdfValue)*SdfValue{
return SdfBtSnapshot(a[0],a[1]);
}));
});
});}
func SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(v28 *SdfValue,v29 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v28=SdfKeep(entry,v28);
v29=SdfKeep(entry,v29);
return SdfKeep(entry,SdfNative([]*SdfValue{v28,v29},[]int{0,0},func(a []*SdfValue)*SdfValue{
return SdfBtDecode(a[0],a[1]);
}));
});
});}
func SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(v31 *SdfValue,v32 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v31=SdfKeep(entry,v31);
v32=SdfKeep(entry,v32);
return SdfKeep(entry,SdfNative([]*SdfValue{v31,v32},[]int{0,0},func(a []*SdfValue)*SdfValue{
return SdfBtEncode(a[0],a[1]);
}));
});
});}
func SdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstring(v35 *SdfValue,v36 *SdfValue) *SdfValue { return sdfNativeSdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstring(SdfNativeBytesUnbox(v35),uint64(SdfNativeU(SdfUnsigned(v36),64))) }
func sdfNativeSdfFF1_59_E3_17_sdf_2ebyte_5ftext1_130_read_5finspection_5fc_5fstring(g35 SdfNativeBytes,g36 uint64) *SdfValue {
// checked non-owning Go native execution
t0:=g35;_=t0;
t1:=t0.Len();_=t1;
g37:=t1;_=g37;
t2:=uint64(0);_=t2;
g38:=t2;_=g38;
for {
t3:=g38;_=t3;
t4:=g37;_=t4;
t5:=(t3<t4);_=t5;
t6:=t5;_=t6;
if t6 {
t7:=g38;_=t7;
t8:=g36;_=t8;
t9:=(t7<=t8);_=t9;
t6=t9;
}
if !t6 {break}
t10:=g35;_=t10;
t11:=g38;_=t11;
t12:=t10.At(t11);_=t12;
t13:=uint8(0);_=t13;
t14:=(t12==t13);_=t14;
if t14 {
t15:=g35;_=t15;
t16:=uint64(0);_=t16;
t17:=g38;_=t17;
t18:=t15.Slice(t16,t17);_=t18;
t19:=t18.Box();_=t19;
t20:=g36;_=t20;
t21:=SdfFromUnsigned(uint64(t20),64);_=t21;
t22:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t19,t21);_=t22;
var t23 *SdfValue;_=t23;
if SdfTag(t22)=="ok" {
g40:=func()string{x:=SdfGet(t22,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g40;
t24:=g40;_=t24;
t25:=g38;_=t25;
t26:=uint64(1);_=t26;
t27:=uint64(SdfNativeAddU(uint64(t25),uint64(t26),64));_=t27;
t28:=sdfRecord14{t24,t27};_=t28;
t29:=sdfRecord14Box(t28);_=t29;
t30:=SdfPack("ok",[]*SdfValue{t29});_=t30;
t23=t30;
} else if SdfTag(t22)=="err" {
v41:=SdfGet(t22,0);_=v41;
t31:=v41;_=t31;
t32:=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure4_Text",[]*SdfValue{t31});_=t32;
t33:=SdfPack("err",[]*SdfValue{t32});_=t33;
t23=t33;
} else { panic(SdfTrap{}) };
return t23;
} else {
}
t34:=g38;_=t34;
t35:=uint64(1);_=t35;
t36:=uint64(SdfNativeAddU(uint64(t34),uint64(t35),64));_=t36;
g38=t36;
}
t37:=g38;_=t37;
t38:=sdfRecord11{t37};_=t38;
t39:=sdfRecord11Box(t38);_=t39;
t40:=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator",[]*SdfValue{t39});_=t40;
t41:=SdfPack("err",[]*SdfValue{t40});_=t41;
return t41;
panic(SdfTrap{})
}
func SdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstring(v43 *SdfValue,v44 *SdfValue) *SdfValue { return sdfNativeSdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstring(SdfNativeBytesUnbox(v43),uint64(SdfNativeU(SdfUnsigned(v44),64))) }
func sdfNativeSdfFF1_55_E3_17_sdf_2ebyte_5ftext1_126_read_5fnative_5fc_5fstring(g43 SdfNativeBytes,g44 uint64) *SdfValue {
// checked non-owning Go native execution
t0:=g43;_=t0;
t1:=t0.Len();_=t1;
g45:=t1;_=g45;
t2:=uint64(0);_=t2;
g46:=t2;_=g46;
for {
t3:=g46;_=t3;
t4:=g45;_=t4;
t5:=(t3<t4);_=t5;
t6:=t5;_=t6;
if t6 {
t7:=g46;_=t7;
t8:=g44;_=t8;
t9:=(t7<t8);_=t9;
t6=t9;
}
if !t6 {break}
t10:=g43;_=t10;
t11:=g46;_=t11;
t12:=t10.At(t11);_=t12;
t13:=uint8(0);_=t13;
t14:=(t12==t13);_=t14;
if t14 {
t15:=g43;_=t15;
t16:=uint64(0);_=t16;
t17:=g46;_=t17;
t18:=t15.Slice(t16,t17);_=t18;
t19:=g46;_=t19;
t20:=uint64(1);_=t20;
t21:=uint64(SdfNativeAddU(uint64(t19),uint64(t20),64));_=t21;
t22:=sdfRecord15{t18,t21};_=t22;
t23:=sdfRecord15Box(t22);_=t23;
t24:=SdfPack("ok",[]*SdfValue{t23});_=t24;
return t24;
} else {
}
t25:=g46;_=t25;
t26:=uint64(1);_=t26;
t27:=uint64(SdfNativeAddU(uint64(t25),uint64(t26),64));_=t27;
g46=t27;
}
t28:=g46;_=t28;
t29:=sdfRecord11{t28};_=t29;
t30:=sdfRecord11Box(t29);_=t30;
t31:=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure17_MissingTerminator",[]*SdfValue{t30});_=t31;
t32:=SdfPack("err",[]*SdfValue{t31});_=t32;
return t32;
panic(SdfTrap{})
}
func SdfFF1_56_E3_17_sdf_2ebyte_5ftext1_127_write_5fnative_5fc_5fstring(v49 *SdfValue,v50 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v49=SdfKeep(entry,v49);
v50=SdfKeep(entry,v50);
return SdfKeep(entry,SdfScope(func(t0 *SdfFrame)*SdfValue{
t1:=v49;_=t1;
t2:=SdfBufferLen(t1);_=t2;
v51:=SdfKeep(t0,SdfMove(t2));_=v51;
t3:=SdfFromUnsigned(0,64);_=t3;
v52:=SdfKeep(t0,SdfMove(t3));_=v52;
SdfLoop("while",53,func()*SdfValue{
return SdfScope(func(t4 *SdfFrame)*SdfValue{
t5:=v52;_=t5;
t6:=v51;_=t6;
t7:=SdfOp("Less", []*SdfValue{t5,t6});_=t7;
return t7;
});
},func()*SdfValue{
return SdfScope(func(t8 *SdfFrame)*SdfValue{
t21:=SdfKeep(t8,SdfScope(func(t9 *SdfFrame)*SdfValue{
t10:=v49;_=t10;
t11:=v52;_=t11;
t12:=SdfRead(t10,t11);_=t12;
t13:=SdfFromUnsigned(0,8);_=t13;
t14:=SdfOp("Equal", []*SdfValue{t12,t13});_=t14;
if SdfTest(t14){return SdfScope(func(t15 *SdfFrame)*SdfValue{
t16:=v52;_=t16;
t17:=SdfPack("SdfTN1_39_E3_17_sdf_2ebyte_5ftext1_110_ByteOffset", []*SdfValue{t16});_=t17;
t18:=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure11_InteriorNul", []*SdfValue{t17});_=t18;
t19:=SdfPack("err", []*SdfValue{t18});_=t19;
SdfExit("return",0,t19);
return SdfUnit();
});}
return SdfScope(func(t20 *SdfFrame)*SdfValue{
return SdfUnit();
});
}));_=t21;
SdfDrop(t21);
t22:=v52;_=t22;
t23:=SdfFromUnsigned(1,64);_=t23;
t24:=SdfOp("CheckedAdd", []*SdfValue{t22,t23});_=t24;
v52=t24;
return SdfUnit();
});
},func()*SdfValue{
return SdfUnit();
});
t40:=SdfKeep(t0,SdfScope(func(t25 *SdfFrame)*SdfValue{
t26:=v51;_=t26;
t27:=SdfFromUnsigned(1,64);_=t27;
t28:=SdfOp("CheckedAdd", []*SdfValue{t26,t27});_=t28;
t29:=v50;_=t29;
t30:=SdfOp("Greater", []*SdfValue{t28,t29});_=t30;
if SdfTest(t30){return SdfScope(func(t31 *SdfFrame)*SdfValue{
t32:=v51;_=t32;
t33:=SdfFromUnsigned(1,64);_=t33;
t34:=SdfOp("CheckedAdd", []*SdfValue{t32,t33});_=t34;
t35:=v50;_=t35;
t36:=SdfPack("SdfTN1_37_E3_17_sdf_2ebyte_5ftext1_19_ByteLimit", []*SdfValue{t34,t35});_=t36;
t37:=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit", []*SdfValue{t36});_=t37;
t38:=SdfPack("err", []*SdfValue{t37});_=t38;
SdfExit("return",0,t38);
return SdfUnit();
});}
return SdfScope(func(t39 *SdfFrame)*SdfValue{
return SdfUnit();
});
}));_=t40;
SdfDrop(t40);
t41:=v51;_=t41;
t42:=SdfFromUnsigned(1,64);_=t42;
t43:=SdfOp("CheckedAdd", []*SdfValue{t41,t42});_=t43;
SdfScope(func(t44 *SdfFrame)*SdfValue{
v54:=SdfKeep(t44,SdfMove(SdfAlloc(t43,"18446744073709551615")));_=v54;
t45:=SdfFromUnsigned(0,64);_=t45;
v55:=SdfKeep(t44,SdfMove(t45));_=v55;
SdfLoop("while",56,func()*SdfValue{
return SdfScope(func(t46 *SdfFrame)*SdfValue{
t47:=v55;_=t47;
t48:=v51;_=t48;
t49:=SdfOp("Less", []*SdfValue{t47,t48});_=t49;
return t49;
});
},func()*SdfValue{
return SdfScope(func(t50 *SdfFrame)*SdfValue{
t51:=v55;_=t51;
t52:=v49;_=t52;
t53:=v55;_=t53;
t54:=SdfRead(t52,t53);_=t54;
SdfWrite(v54,t51,t54);
t55:=v55;_=t55;
t56:=SdfFromUnsigned(1,64);_=t56;
t57:=SdfOp("CheckedAdd", []*SdfValue{t55,t56});_=t57;
v55=t57;
return SdfUnit();
});
},func()*SdfValue{
return SdfUnit();
});
t58:=v51;_=t58;
t59:=SdfFromUnsigned(0,8);_=t59;
SdfWrite(v54,t58,t59);
t71:=SdfKeep(t44,SdfScope(func(t60 *SdfFrame)*SdfValue{
t63:=SdfKeep(t60,SdfScope(func(t61 *SdfFrame)*SdfValue{
t62:=v50;_=t62;
return SdfFF1_36_E3_17_sdf_2ebyte_5ftext1_18_snapshot(SdfView(v54,false),t62);
}));_=t63;
if SdfTag(t63)=="ok"{return SdfScope(func(t64 *SdfFrame)*SdfValue{
v57:=SdfKeep(t64,SdfMove(SdfGet(t63,0)));_=v57;
t65:=v57;_=t65;
t66:=SdfPack("ok", []*SdfValue{t65});_=t66;
return t66;
});}
if SdfTag(t63)=="err"{return SdfScope(func(t67 *SdfFrame)*SdfValue{
v58:=SdfKeep(t67,SdfMove(SdfGet(t63,0)));_=v58;
t68:=v58;_=t68;
t69:=SdfPack("MM2_43_E3_17_sdf_2ebyte_5ftext1_114_CStringFailure5_Limit", []*SdfValue{t68});_=t69;
t70:=SdfPack("err", []*SdfValue{t69});_=t70;
return t70;
});}
return SdfFail();
}));_=t71;
SdfExit("return",0,t71);
return SdfUnit();
});
return SdfUnit();
}));
});
});}
func SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArg(v63 *SdfValue,v64 *SdfValue) *SdfValue { return sdfRecord0Box(sdfNativeSdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArg(func()string{x:=v63;SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),func()string{x:=v64;SdfCheckShape(x,"string",0,0,false);return SdfString(x)}())) }
func sdfNativeSdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArg(g63 string,g64 string) sdfRecord0 {
// checked non-owning Go native execution
t0:=g63;_=t0;
t1:=g64;_=t1;
t2:=sdfRecord0{t0,t1};_=t2;
return t2;
panic(SdfTrap{})
}
func SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage(v70 *SdfValue,v71 *SdfValue,v72 *SdfValue) *SdfValue { return sdfRecord1Box(sdfNativeSdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage(func()string{x:=v70;SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),sdfOption0Unbox(v71),sdfSequence0Unbox(v72))) }
func sdfNativeSdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage(g70 string,g71 SdfPresence[string],g72 []sdfRecord0) sdfRecord1 {
// checked non-owning Go native execution
t0:=g70;_=t0;
t1:=g71;_=t1;
t2:=g72;_=t2;
t3:=sdfRecord1{t0,t1,t2};_=t3;
return t3;
panic(SdfTrap{})
}
func SdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(v77 *SdfValue,v78 *SdfValue) *SdfValue { return sdfRecord5Box(sdfNativeSdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(sdfRecord4Unbox(v77),sdfOption1Unbox(v78))) }
func sdfNativeSdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(g77 sdfRecord4,g78 SdfPresence[sdfRecord1]) sdfRecord5 {
// checked non-owning Go native execution
t0:=g77;_=t0;
t1:=g78;_=t1;
t2:=sdfRecord5{t0,t1};_=t2;
return t2;
panic(SdfTrap{})
}
func SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(v83 *SdfValue,v84 *SdfValue) *SdfValue { return sdfRecord6Box(sdfNativeSdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(sdfRecord4Unbox(v83),func()string{x:=v84;SdfCheckShape(x,"string",0,0,false);return SdfString(x)}())) }
func sdfNativeSdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(g83 sdfRecord4,g84 string) sdfRecord6 {
// checked non-owning Go native execution
t0:=g83;_=t0;
t1:=g84;_=t1;
t2:=sdfRecord6{t0,t1};_=t2;
return t2;
panic(SdfTrap{})
}
func SdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(v89 *SdfValue,v90 *SdfValue) *SdfValue { return sdfRecord7Box(sdfNativeSdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(sdfRecord1Unbox(v89),sdfSequence3Unbox(v90))) }
func sdfNativeSdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(g89 sdfRecord1,g90 []sdfRecord6) sdfRecord7 {
// checked non-owning Go native execution
t0:=g89;_=t0;
t1:=g90;_=t1;
t2:=sdfRecord7{t0,t1};_=t2;
return t2;
panic(SdfTrap{})
}
func SdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(v100 *SdfValue,v101 *SdfValue,v102 *SdfValue,v103 *SdfValue,v104 *SdfValue,v105 *SdfValue,v106 *SdfValue) *SdfValue { return sdfRecord8Box(sdfNativeSdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(func()string{x:=v100;SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),sdfOption0Unbox(v101),sdfRecord1Unbox(v102),sdfOption3Unbox(v103),sdfSequence2Unbox(v104),sdfSequence1Unbox(v105),sdfSequence4Unbox(v106))) }
func sdfNativeSdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(g100 string,g101 SdfPresence[string],g102 sdfRecord1,g103 SdfPresence[sdfRecord4],g104 []sdfRecord5,g105 []sdfRecord1,g106 []sdfRecord7) sdfRecord8 {
// checked non-owning Go native execution
t0:=g100;_=t0;
t1:=g101;_=t1;
t2:=g102;_=t2;
t3:=g103;_=t3;
t4:=g104;_=t4;
t5:=g105;_=t5;
t6:=g106;_=t6;
t7:=sdfRecord8{t0,t1,t2,t3,t4,t5,t6};_=t7;
return t7;
panic(SdfTrap{})
}
func SdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(v110 *SdfValue) *SdfValue { return sdfRecord12Box(sdfNativeSdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(sdfSequence5Unbox(v110))) }
func sdfNativeSdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(g110 []sdfRecord8) sdfRecord12 {
// checked non-owning Go native execution
t0:=g110;_=t0;
t1:=sdfRecord12{t0};_=t1;
return t1;
panic(SdfTrap{})
}
func SdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot(v115 *SdfValue,v116 *SdfValue) *SdfValue { return sdfRecord9Box(sdfNativeSdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot(func()string{x:=v115;SdfCheckShape(x,"string",0,0,false);return SdfString(x)}(),SdfNativeBytesUnbox(v116))) }
func sdfNativeSdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot(g115 string,g116 SdfNativeBytes) sdfRecord9 {
// checked non-owning Go native execution
t0:=g115;_=t0;
t1:=g116;_=t1;
t2:=sdfRecord9{t0,t1};_=t2;
return t2;
panic(SdfTrap{})
}
func sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(v118 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v118=SdfKeep(entry,v118);
return SdfKeep(entry,SdfScope(func(t0 *SdfFrame)*SdfValue{
t1:=v118;_=t1;
v119:=SdfKeep(t0,SdfMove(t1));_=v119;
t2:=SdfBytes([]*SdfValue{});_=t2;
v120:=SdfKeep(t0,SdfMove(t2));_=v120;
SdfLoop("do",121,func()*SdfValue{
return SdfScope(func(t3 *SdfFrame)*SdfValue{
t4:=v119;_=t4;
t5:=SdfFromUnsigned(0,64);_=t5;
t6:=SdfOp("Greater", []*SdfValue{t4,t5});_=t6;
return t6;
});
},func()*SdfValue{
return SdfScope(func(t7 *SdfFrame)*SdfValue{
t8:=SdfFromUnsigned(48,64);_=t8;
t9:=v119;_=t9;
t10:=SdfFromUnsigned(10,64);_=t10;
t11:=SdfOp("CheckedRemainder", []*SdfValue{t9,t10});_=t11;
t12:=SdfOp("CheckedAdd", []*SdfValue{t8,t11});_=t12;
t13:=SdfConvert(t12,8,false);_=t13;
t14:=SdfBytes([]*SdfValue{t13});_=t14;
t15:=v120;_=t15;
t16:=SdfConcatBytes(t14,t15);_=t16;
v120=t16;
t17:=v119;_=t17;
t18:=SdfFromUnsigned(10,64);_=t18;
t19:=SdfOp("CheckedDivide", []*SdfValue{t17,t18});_=t19;
v119=t19;
return SdfUnit();
});
},func()*SdfValue{
return SdfUnit();
});
t20:=v120;_=t20;
t21:=SdfPack("ok", []*SdfValue{t20});_=t21;
return t21;
}));
});
});}
func sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(v123 *SdfValue) *SdfValue { return sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(func()string{x:=v123;SdfCheckShape(x,"string",0,0,false);return SdfString(x)}()) }
func sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(g123 string) *SdfValue {
// checked non-owning Go native execution
t0:=g123;_=t0;
t1:=SdfTextChecked(t0);_=t1;
t2:=uint64(18446744073709551615);_=t2;
t3:=SdfFromUnsigned(uint64(t2),64);_=t3;
t4:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t1,t3);_=t4;
var t5 SdfNativeBytes;_=t5;
if SdfTag(t4)=="ok" {
g129:=SdfNativeBytesUnbox(SdfGet(t4,0));_=g129;
t6:=g129;_=t6;
t5=t6;
} else if SdfTag(t4)=="err" {
v130:=SdfGet(t4,0);_=v130;
t7:="invalid-text";_=t7;
t8:=SdfTextChecked(t7);_=t8;
t9:=SdfPack("err",[]*SdfValue{t8});_=t9;
return t9;
} else { panic(SdfTrap{}) };
g124:=t5;_=g124;
t10:=uint8(34);_=t10;
t11:=SdfNativeBytesImport([]byte{t10});_=t11;
g125:=t11;_=g125;
t12:=uint64(0);_=t12;
g126:=t12;_=g126;
for {
t13:=g126;_=t13;
t14:=g124;_=t14;
t15:=t14.Len();_=t15;
t16:=(t13<t15);_=t16;
if !t16 {break}
t17:=g124;_=t17;
t18:=g126;_=t18;
t19:=t17.At(t18);_=t19;
g128:=t19;_=g128;
t20:=g125;_=t20;
t21:=g128;_=t21;
t22:=uint8(34);_=t22;
t23:=(t21==t22);_=t23;
var t24 SdfNativeBytes;_=t24;
if t23 {
t25:=uint8(92);_=t25;
t26:=uint8(34);_=t26;
t27:=SdfNativeBytesImport([]byte{t25,t26});_=t27;
t24=t27;
} else {
t28:=g128;_=t28;
t29:=uint8(92);_=t29;
t30:=(t28==t29);_=t30;
var t31 SdfNativeBytes;_=t31;
if t30 {
t32:=uint8(92);_=t32;
t33:=uint8(92);_=t33;
t34:=SdfNativeBytesImport([]byte{t32,t33});_=t34;
t31=t34;
} else {
t35:=g128;_=t35;
t36:=uint8(32);_=t36;
t37:=(t35<t36);_=t37;
var t38 SdfNativeBytes;_=t38;
if t37 {
t39:=uint8(92);_=t39;
t40:=uint8(117);_=t40;
t41:=uint8(48);_=t41;
t42:=uint8(48);_=t42;
t43:=SdfNativeBytesImport([]byte{t39,t40,t41,t42});_=t43;
t44:=uint8(48);_=t44;
t45:=uint8(49);_=t45;
t46:=uint8(50);_=t46;
t47:=uint8(51);_=t47;
t48:=uint8(52);_=t48;
t49:=uint8(53);_=t49;
t50:=uint8(54);_=t50;
t51:=uint8(55);_=t51;
t52:=uint8(56);_=t52;
t53:=uint8(57);_=t53;
t54:=uint8(97);_=t54;
t55:=uint8(98);_=t55;
t56:=uint8(99);_=t56;
t57:=uint8(100);_=t57;
t58:=uint8(101);_=t58;
t59:=uint8(102);_=t59;
t60:=SdfNativeBytesImport([]byte{t44,t45,t46,t47,t48,t49,t50,t51,t52,t53,t54,t55,t56,t57,t58,t59});_=t60;
t61:=g128;_=t61;
t62:=uint64(t61);_=t62;
t63:=uint64(16);_=t63;
t64:=uint64(SdfNativeDivU(uint64(t62),uint64(t63),64));_=t64;
t65:=uint64(1);_=t65;
t66:=t60.Slice(t64,t65);_=t66;
t67:=SdfNativeBytesConcat(t43,t66);_=t67;
t68:=uint8(48);_=t68;
t69:=uint8(49);_=t69;
t70:=uint8(50);_=t70;
t71:=uint8(51);_=t71;
t72:=uint8(52);_=t72;
t73:=uint8(53);_=t73;
t74:=uint8(54);_=t74;
t75:=uint8(55);_=t75;
t76:=uint8(56);_=t76;
t77:=uint8(57);_=t77;
t78:=uint8(97);_=t78;
t79:=uint8(98);_=t79;
t80:=uint8(99);_=t80;
t81:=uint8(100);_=t81;
t82:=uint8(101);_=t82;
t83:=uint8(102);_=t83;
t84:=SdfNativeBytesImport([]byte{t68,t69,t70,t71,t72,t73,t74,t75,t76,t77,t78,t79,t80,t81,t82,t83});_=t84;
t85:=g128;_=t85;
t86:=uint64(t85);_=t86;
t87:=uint64(16);_=t87;
t88:=uint64(SdfNativeRemU(uint64(t86),uint64(t87),64));_=t88;
t89:=uint64(1);_=t89;
t90:=t84.Slice(t88,t89);_=t90;
t91:=SdfNativeBytesConcat(t67,t90);_=t91;
t38=t91;
} else {
t92:=g128;_=t92;
t93:=SdfNativeBytesImport([]byte{t92});_=t93;
t38=t93;
}
t31=t38;
}
t24=t31;
}
t94:=SdfNativeBytesConcat(t20,t24);_=t94;
g125=t94;
t95:=g126;_=t95;
t96:=uint64(1);_=t96;
t97:=uint64(SdfNativeAddU(uint64(t95),uint64(t96),64));_=t97;
g126=t97;
}
t98:=g125;_=t98;
t99:=uint8(34);_=t99;
t100:=SdfNativeBytesImport([]byte{t99});_=t100;
t101:=SdfNativeBytesConcat(t98,t100);_=t101;
t102:=t101.Box();_=t102;
t103:=SdfPack("ok",[]*SdfValue{t102});_=t103;
return t103;
panic(SdfTrap{})
}
func sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_75(v135 *SdfValue,v136 *SdfValue) *SdfValue { return sdfRecord13Box(sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_75(sdfRecord4Unbox(v135),sdfOption3Unbox(v136))) }
func sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_75(g135 sdfRecord4,g136 SdfPresence[sdfRecord4]) sdfRecord13 {
// checked non-owning Go native execution
t0:=g135;_=t0;
t1:=g136;_=t1;
t2:=sdfRecord13{t0,t1};_=t2;
return t2;
panic(SdfTrap{})
}
func sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(v138 *SdfValue,v139 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v138=SdfKeep(entry,v138);
v139=SdfKeep(entry,v139);
return SdfKeep(entry,SdfScope(func(t0 *SdfFrame)*SdfValue{
t12:=SdfKeep(t0,SdfScope(func(t1 *SdfFrame)*SdfValue{
t2:=v138;_=t2;
t3:=SdfGet(t2,3);_=t3;
t4:=SdfPack("none",[]*SdfValue{});_=t4;
t5:=SdfOp("Equal", []*SdfValue{t3,t4});_=t5;
if SdfTest(t5){return SdfScope(func(t6 *SdfFrame)*SdfValue{
t7:=v138;_=t7;
t8:=SdfPack("none",[]*SdfValue{});_=t8;
t9:=SdfPack("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", []*SdfValue{t7,t8});_=t9;
t10:=SdfPack("ok", []*SdfValue{t9});_=t10;
SdfExit("return",0,t10);
return SdfUnit();
});}
return SdfScope(func(t11 *SdfFrame)*SdfValue{
return SdfUnit();
});
}));_=t12;
SdfDrop(t12);
t13:=v139;_=t13;
SdfEach(t13,141,func(t14 *SdfValue)*SdfValue{
return SdfScope(func(t15 *SdfFrame)*SdfValue{
v140:=SdfKeep(t15,SdfMove(t14));_=v140;
t133:=SdfKeep(t15,SdfScope(func(t16 *SdfFrame)*SdfValue{
t17:=v140;_=t17;
t18:=SdfGet(t17,0);_=t18;
t19:=v138;_=t19;
t20:=SdfGet(t19,0);_=t20;
t21:=SdfOp("Equal", []*SdfValue{t18,t20});_=t21;
if SdfTest(t21){return SdfScope(func(t22 *SdfFrame)*SdfValue{
t23:=v140;_=t23;
t24:=SdfGet(t23,1);_=t24;
v142:=SdfKeep(t22,SdfMove(t24));_=v142;
t39:=SdfKeep(t22,SdfScope(func(t25 *SdfFrame)*SdfValue{
t26:=v138;_=t26;
t27:=SdfGet(t26,0);_=t27;
t28:=v142;_=t28;
t29:=v138;_=t29;
t30:=SdfGet(t29,1);_=t30;
t31:=v138;_=t31;
t32:=SdfGet(t31,2);_=t32;
t33:=SdfDepprovenance.SdfFF1_51_E3_16_sdf_2eprovenance9_0_2e2_2e015_text_5flocation(t27,t28,t30,t32);_=t33;
if SdfTag(t33)=="ok"{return SdfScope(func(t34 *SdfFrame)*SdfValue{
v150:=SdfKeep(t34,SdfMove(SdfGet(t33,0)));_=v150;
t35:=v150;_=t35;
return t35;
});}
if SdfTag(t33)=="err"{return SdfScope(func(t36 *SdfFrame)*SdfValue{
v151:=SdfKeep(t36,SdfMove(SdfGet(t33,0)));_=v151;
t37:=v151;_=t37;
t38:=SdfPack("err", []*SdfValue{t37});_=t38;
SdfExit("return",0,t38);
return SdfUnit();
});}
return SdfFail();
}));_=t39;
v143:=SdfKeep(t22,SdfMove(t39));_=v143;
t50:=SdfKeep(t22,SdfScope(func(t40 *SdfFrame)*SdfValue{
t41:=v143;_=t41;
t42:=SdfGet(t41,4);_=t42;
t43:=v138;_=t43;
t44:=SdfGet(t43,4);_=t44;
t45:=SdfOp("NotEqual", []*SdfValue{t42,t44});_=t45;
if SdfTest(t45){return SdfScope(func(t46 *SdfFrame)*SdfValue{
t47:=SdfText("source-snapshot-mismatch");_=t47;
t48:=SdfPack("err", []*SdfValue{t47});_=t48;
SdfExit("return",0,t48);
return SdfUnit();
});}
return SdfScope(func(t49 *SdfFrame)*SdfValue{
return SdfUnit();
});
}));_=t50;
SdfDrop(t50);
t51:=SdfFromUnsigned(0,64);_=t51;
v145:=SdfKeep(t22,SdfMove(t51));_=v145;
t52:=v138;_=t52;
t53:=SdfGet(t52,1);_=t53;
v146:=SdfKeep(t22,SdfMove(t53));_=v146;
t54:=SdfFromUnsigned(0,64);_=t54;
v149:=t54;_=v149;
SdfLoop("counted",147,func()*SdfValue{
return SdfScope(func(t55 *SdfFrame)*SdfValue{
t56:=v149;_=t56;
t57:=v138;_=t57;
t58:=SdfGet(t57,1);_=t58;
t59:=SdfOp("Less", []*SdfValue{t56,t58});_=t59;
return t59;
});
},func()*SdfValue{
return SdfScope(func(t60 *SdfFrame)*SdfValue{
t72:=SdfKeep(t60,SdfScope(func(t61 *SdfFrame)*SdfValue{
t62:=v142;_=t62;
t63:=v149;_=t63;
t64:=SdfRead(t62,t63);_=t64;
t65:=SdfFromUnsigned(10,8);_=t65;
t66:=SdfOp("Equal", []*SdfValue{t64,t65});_=t66;
if SdfTest(t66){return SdfScope(func(t67 *SdfFrame)*SdfValue{
t68:=v149;_=t68;
t69:=SdfFromUnsigned(1,64);_=t69;
t70:=SdfOp("CheckedAdd", []*SdfValue{t68,t69});_=t70;
v145=t70;
return SdfUnit();
});}
return SdfScope(func(t71 *SdfFrame)*SdfValue{
return SdfUnit();
});
}));_=t72;
SdfDrop(t72);
return SdfUnit();
});
},func()*SdfValue{
v149=SdfOp("CheckedAdd",[]*SdfValue{v149,SdfN("1",64,false)});return SdfUnit();
});
SdfLoop("while",148,func()*SdfValue{
return SdfScope(func(t73 *SdfFrame)*SdfValue{
t84:=SdfKeep(t73,SdfScope(func(t74 *SdfFrame)*SdfValue{
t75:=v146;_=t75;
t76:=v142;_=t76;
t77:=SdfBufferLen(t76);_=t77;
t78:=SdfOp("Less", []*SdfValue{t75,t77});_=t78;
if !SdfTest(t78){return t78;}
t79:=v142;_=t79;
t80:=v146;_=t80;
t81:=SdfRead(t79,t80);_=t81;
t82:=SdfFromUnsigned(10,8);_=t82;
t83:=SdfOp("NotEqual", []*SdfValue{t81,t82});_=t83;
return t83;
}));_=t84;
return t84;
});
},func()*SdfValue{
return SdfScope(func(t85 *SdfFrame)*SdfValue{
t86:=v146;_=t86;
t87:=SdfFromUnsigned(1,64);_=t87;
t88:=SdfOp("CheckedAdd", []*SdfValue{t86,t87});_=t88;
v146=t88;
return SdfUnit();
});
},func()*SdfValue{
return SdfUnit();
});
t113:=SdfKeep(t22,SdfScope(func(t89 *SdfFrame)*SdfValue{
t107:=SdfKeep(t89,SdfScope(func(t90 *SdfFrame)*SdfValue{
t91:=v146;_=t91;
t92:=v142;_=t92;
t93:=SdfBufferLen(t92);_=t93;
t94:=SdfOp("Less", []*SdfValue{t91,t93});_=t94;
if !SdfTest(t94){return t94;}
t106:=SdfKeep(t90,SdfScope(func(t95 *SdfFrame)*SdfValue{
t96:=v146;_=t96;
t97:=v145;_=t97;
t98:=SdfOp("Greater", []*SdfValue{t96,t97});_=t98;
if !SdfTest(t98){return t98;}
t99:=v142;_=t99;
t100:=v146;_=t100;
t101:=SdfFromUnsigned(1,64);_=t101;
t102:=SdfOp("CheckedSubtract", []*SdfValue{t100,t101});_=t102;
t103:=SdfRead(t99,t102);_=t103;
t104:=SdfFromUnsigned(13,8);_=t104;
t105:=SdfOp("Equal", []*SdfValue{t103,t104});_=t105;
return t105;
}));_=t106;
return t106;
}));_=t107;
if SdfTest(t107){return SdfScope(func(t108 *SdfFrame)*SdfValue{
t109:=v146;_=t109;
t110:=SdfFromUnsigned(1,64);_=t110;
t111:=SdfOp("CheckedSubtract", []*SdfValue{t109,t110});_=t111;
v146=t111;
return SdfUnit();
});}
return SdfScope(func(t112 *SdfFrame)*SdfValue{
return SdfUnit();
});
}));_=t113;
SdfDrop(t113);
t126:=SdfKeep(t22,SdfScope(func(t114 *SdfFrame)*SdfValue{
t115:=v138;_=t115;
t116:=SdfGet(t115,0);_=t116;
t117:=v142;_=t117;
t118:=v145;_=t118;
t119:=v146;_=t119;
t120:=SdfDepprovenance.SdfFF1_51_E3_16_sdf_2eprovenance9_0_2e2_2e015_text_5flocation(t116,t117,t118,t119);_=t120;
if SdfTag(t120)=="ok"{return SdfScope(func(t121 *SdfFrame)*SdfValue{
v152:=SdfKeep(t121,SdfMove(SdfGet(t120,0)));_=v152;
t122:=v152;_=t122;
return t122;
});}
if SdfTag(t120)=="err"{return SdfScope(func(t123 *SdfFrame)*SdfValue{
v153:=SdfKeep(t123,SdfMove(SdfGet(t120,0)));_=v153;
t124:=v153;_=t124;
t125:=SdfPack("err", []*SdfValue{t124});_=t125;
SdfExit("return",0,t125);
return SdfUnit();
});}
return SdfFail();
}));_=t126;
v144:=SdfKeep(t22,SdfMove(t126));_=v144;
t127:=v143;_=t127;
t128:=v144;_=t128;
t129:=SdfPack("some", []*SdfValue{t128});_=t129;
t130:=SdfPack("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", []*SdfValue{t127,t129});_=t130;
t131:=SdfPack("ok", []*SdfValue{t130});_=t131;
SdfExit("return",0,t131);
return SdfUnit();
});}
return SdfScope(func(t132 *SdfFrame)*SdfValue{
return SdfUnit();
});
}));_=t133;
SdfDrop(t133);
return SdfUnit();
});
});
t134:=v138;_=t134;
t135:=SdfPack("none",[]*SdfValue{});_=t135;
t136:=SdfPack("SdfTN1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_72", []*SdfValue{t134,t135});_=t136;
t137:=SdfPack("ok", []*SdfValue{t136});_=t137;
return t137;
}));
});
});}
func sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(v155 *SdfValue) *SdfValue { return sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(sdfRecord2Unbox(v155)) }
func sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(g155 sdfRecord2) *SdfValue {
// checked non-owning Go native execution
t0:=uint8(123);_=t0;
t1:=SdfNativeBytesImport([]byte{t0});_=t1;
t2:=uint8(34);_=t2;
t3:=uint8(111);_=t3;
t4:=uint8(102);_=t4;
t5:=uint8(102);_=t5;
t6:=uint8(115);_=t6;
t7:=uint8(101);_=t7;
t8:=uint8(116);_=t8;
t9:=uint8(34);_=t9;
t10:=uint8(58);_=t10;
t11:=SdfNativeBytesImport([]byte{t2,t3,t4,t5,t6,t7,t8,t9,t10});_=t11;
t12:=SdfNativeBytesConcat(t1,t11);_=t12;
t13:=g155;_=t13;
t14:=t13.F0;_=t14;
t15:=SdfFromUnsigned(uint64(t14),64);_=t15;
t16:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t15);_=t16;
var t17 SdfNativeBytes;_=t17;
if SdfTag(t16)=="ok" {
g156:=SdfNativeBytesUnbox(SdfGet(t16,0));_=g156;
t18:=g156;_=t18;
t17=t18;
} else if SdfTag(t16)=="err" {
g157:=func()string{x:=SdfGet(t16,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g157;
t19:=g157;_=t19;
t20:=SdfTextChecked(t19);_=t20;
t21:=SdfPack("err",[]*SdfValue{t20});_=t21;
return t21;
} else { panic(SdfTrap{}) };
t22:=SdfNativeBytesConcat(t12,t17);_=t22;
t23:=uint8(44);_=t23;
t24:=SdfNativeBytesImport([]byte{t23});_=t24;
t25:=SdfNativeBytesConcat(t22,t24);_=t25;
t26:=uint8(34);_=t26;
t27:=uint8(108);_=t27;
t28:=uint8(105);_=t28;
t29:=uint8(110);_=t29;
t30:=uint8(101);_=t30;
t31:=uint8(34);_=t31;
t32:=uint8(58);_=t32;
t33:=SdfNativeBytesImport([]byte{t26,t27,t28,t29,t30,t31,t32});_=t33;
t34:=SdfNativeBytesConcat(t25,t33);_=t34;
t35:=g155;_=t35;
t36:=t35.F1;_=t36;
t37:=SdfFromUnsigned(uint64(t36),64);_=t37;
t38:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t37);_=t38;
var t39 SdfNativeBytes;_=t39;
if SdfTag(t38)=="ok" {
g158:=SdfNativeBytesUnbox(SdfGet(t38,0));_=g158;
t40:=g158;_=t40;
t39=t40;
} else if SdfTag(t38)=="err" {
g159:=func()string{x:=SdfGet(t38,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g159;
t41:=g159;_=t41;
t42:=SdfTextChecked(t41);_=t42;
t43:=SdfPack("err",[]*SdfValue{t42});_=t43;
return t43;
} else { panic(SdfTrap{}) };
t44:=SdfNativeBytesConcat(t34,t39);_=t44;
t45:=uint8(44);_=t45;
t46:=SdfNativeBytesImport([]byte{t45});_=t46;
t47:=SdfNativeBytesConcat(t44,t46);_=t47;
t48:=uint8(34);_=t48;
t49:=uint8(99);_=t49;
t50:=uint8(111);_=t50;
t51:=uint8(108);_=t51;
t52:=uint8(117);_=t52;
t53:=uint8(109);_=t53;
t54:=uint8(110);_=t54;
t55:=uint8(34);_=t55;
t56:=uint8(58);_=t56;
t57:=SdfNativeBytesImport([]byte{t48,t49,t50,t51,t52,t53,t54,t55,t56});_=t57;
t58:=SdfNativeBytesConcat(t47,t57);_=t58;
t59:=g155;_=t59;
t60:=t59.F2;_=t60;
t61:=SdfFromUnsigned(uint64(t60),64);_=t61;
t62:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t61);_=t62;
var t63 SdfNativeBytes;_=t63;
if SdfTag(t62)=="ok" {
g160:=SdfNativeBytesUnbox(SdfGet(t62,0));_=g160;
t64:=g160;_=t64;
t63=t64;
} else if SdfTag(t62)=="err" {
g161:=func()string{x:=SdfGet(t62,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g161;
t65:=g161;_=t65;
t66:=SdfTextChecked(t65);_=t66;
t67:=SdfPack("err",[]*SdfValue{t66});_=t67;
return t67;
} else { panic(SdfTrap{}) };
t68:=SdfNativeBytesConcat(t58,t63);_=t68;
t69:=uint8(125);_=t69;
t70:=SdfNativeBytesImport([]byte{t69});_=t70;
t71:=SdfNativeBytesConcat(t68,t70);_=t71;
t72:=t71.Box();_=t72;
t73:=SdfPack("ok",[]*SdfValue{t72});_=t73;
return t73;
panic(SdfTrap{})
}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(v163 *SdfValue,v164 *SdfValue) *SdfValue { return sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(sdfRecord4Unbox(v163),sdfSequence6Unbox(v164)) }
func sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(g163 sdfRecord4,g164 []sdfRecord9) *SdfValue {
// checked non-owning Go native execution
t0:=g163;_=t0;
t1:=sdfRecord4Box(t0);_=t1;
t2:=g164;_=t2;
t3:=sdfSequence6Box(t2);_=t3;
t4:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(t1,t3);_=t4;
var t5 sdfRecord13;_=t5;
if SdfTag(t4)=="ok" {
g166:=sdfRecord13Unbox(SdfGet(t4,0));_=g166;
t6:=g166;_=t6;
t5=t6;
} else if SdfTag(t4)=="err" {
g167:=func()string{x:=SdfGet(t4,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g167;
t7:=g167;_=t7;
t8:=SdfTextChecked(t7);_=t8;
t9:=SdfPack("err",[]*SdfValue{t8});_=t9;
return t9;
} else { panic(SdfTrap{}) };
g165:=t5;_=g165;
t10:=uint8(123);_=t10;
t11:=SdfNativeBytesImport([]byte{t10});_=t11;
t12:=uint8(34);_=t12;
t13:=uint8(115);_=t13;
t14:=uint8(111);_=t14;
t15:=uint8(117);_=t15;
t16:=uint8(114);_=t16;
t17:=uint8(99);_=t17;
t18:=uint8(101);_=t18;
t19:=uint8(34);_=t19;
t20:=uint8(58);_=t20;
t21:=SdfNativeBytesImport([]byte{t12,t13,t14,t15,t16,t17,t18,t19,t20});_=t21;
t22:=SdfNativeBytesConcat(t11,t21);_=t22;
t23:=g165;_=t23;
t24:=t23.F0;_=t24;
t25:=t24.F0;_=t25;
t26:=sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t25);_=t26;
var t27 SdfNativeBytes;_=t27;
if SdfTag(t26)=="ok" {
g168:=SdfNativeBytesUnbox(SdfGet(t26,0));_=g168;
t28:=g168;_=t28;
t27=t28;
} else if SdfTag(t26)=="err" {
g169:=func()string{x:=SdfGet(t26,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g169;
t29:=g169;_=t29;
t30:=SdfTextChecked(t29);_=t30;
t31:=SdfPack("err",[]*SdfValue{t30});_=t31;
return t31;
} else { panic(SdfTrap{}) };
t32:=SdfNativeBytesConcat(t22,t27);_=t32;
t33:=uint8(44);_=t33;
t34:=SdfNativeBytesImport([]byte{t33});_=t34;
t35:=SdfNativeBytesConcat(t32,t34);_=t35;
t36:=uint8(34);_=t36;
t37:=uint8(115);_=t37;
t38:=uint8(116);_=t38;
t39:=uint8(97);_=t39;
t40:=uint8(114);_=t40;
t41:=uint8(116);_=t41;
t42:=uint8(34);_=t42;
t43:=uint8(58);_=t43;
t44:=SdfNativeBytesImport([]byte{t36,t37,t38,t39,t40,t41,t42,t43});_=t44;
t45:=SdfNativeBytesConcat(t35,t44);_=t45;
t46:=g165;_=t46;
t47:=t46.F0;_=t47;
t48:=t47.F1;_=t48;
t49:=SdfFromUnsigned(uint64(t48),64);_=t49;
t50:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t49);_=t50;
var t51 SdfNativeBytes;_=t51;
if SdfTag(t50)=="ok" {
g170:=SdfNativeBytesUnbox(SdfGet(t50,0));_=g170;
t52:=g170;_=t52;
t51=t52;
} else if SdfTag(t50)=="err" {
g171:=func()string{x:=SdfGet(t50,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g171;
t53:=g171;_=t53;
t54:=SdfTextChecked(t53);_=t54;
t55:=SdfPack("err",[]*SdfValue{t54});_=t55;
return t55;
} else { panic(SdfTrap{}) };
t56:=SdfNativeBytesConcat(t45,t51);_=t56;
t57:=uint8(44);_=t57;
t58:=SdfNativeBytesImport([]byte{t57});_=t58;
t59:=SdfNativeBytesConcat(t56,t58);_=t59;
t60:=uint8(34);_=t60;
t61:=uint8(101);_=t61;
t62:=uint8(110);_=t62;
t63:=uint8(100);_=t63;
t64:=uint8(34);_=t64;
t65:=uint8(58);_=t65;
t66:=SdfNativeBytesImport([]byte{t60,t61,t62,t63,t64,t65});_=t66;
t67:=SdfNativeBytesConcat(t59,t66);_=t67;
t68:=g165;_=t68;
t69:=t68.F0;_=t69;
t70:=t69.F2;_=t70;
t71:=SdfFromUnsigned(uint64(t70),64);_=t71;
t72:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t71);_=t72;
var t73 SdfNativeBytes;_=t73;
if SdfTag(t72)=="ok" {
g172:=SdfNativeBytesUnbox(SdfGet(t72,0));_=g172;
t74:=g172;_=t74;
t73=t74;
} else if SdfTag(t72)=="err" {
g173:=func()string{x:=SdfGet(t72,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g173;
t75:=g173;_=t75;
t76:=SdfTextChecked(t75);_=t76;
t77:=SdfPack("err",[]*SdfValue{t76});_=t77;
return t77;
} else { panic(SdfTrap{}) };
t78:=SdfNativeBytesConcat(t67,t73);_=t78;
t79:=uint8(44);_=t79;
t80:=SdfNativeBytesImport([]byte{t79});_=t80;
t81:=SdfNativeBytesConcat(t78,t80);_=t81;
t82:=uint8(34);_=t82;
t83:=uint8(116);_=t83;
t84:=uint8(101);_=t84;
t85:=uint8(120);_=t85;
t86:=uint8(116);_=t86;
t87:=uint8(34);_=t87;
t88:=uint8(58);_=t88;
t89:=SdfNativeBytesImport([]byte{t82,t83,t84,t85,t86,t87,t88});_=t89;
t90:=SdfNativeBytesConcat(t81,t89);_=t90;
t91:=g165;_=t91;
t92:=t91.F0;_=t92;
t93:=t92.F3;_=t93;
t94:=sdfOption2Box(t93);_=t94;
var t95 SdfNativeBytes;_=t95;
if SdfTag(t94)=="some" {
g174:=sdfRecord3Unbox(SdfGet(t94,0));_=g174;
t96:=uint8(123);_=t96;
t97:=SdfNativeBytesImport([]byte{t96});_=t97;
t98:=uint8(34);_=t98;
t99:=uint8(115);_=t99;
t100:=uint8(116);_=t100;
t101:=uint8(97);_=t101;
t102:=uint8(114);_=t102;
t103:=uint8(116);_=t103;
t104:=uint8(34);_=t104;
t105:=uint8(58);_=t105;
t106:=SdfNativeBytesImport([]byte{t98,t99,t100,t101,t102,t103,t104,t105});_=t106;
t107:=SdfNativeBytesConcat(t97,t106);_=t107;
t108:=g174;_=t108;
t109:=t108.F0;_=t109;
t110:=sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(t109);_=t110;
var t111 SdfNativeBytes;_=t111;
if SdfTag(t110)=="ok" {
g175:=SdfNativeBytesUnbox(SdfGet(t110,0));_=g175;
t112:=g175;_=t112;
t111=t112;
} else if SdfTag(t110)=="err" {
g176:=func()string{x:=SdfGet(t110,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g176;
t113:=g176;_=t113;
t114:=SdfTextChecked(t113);_=t114;
t115:=SdfPack("err",[]*SdfValue{t114});_=t115;
return t115;
} else { panic(SdfTrap{}) };
t116:=SdfNativeBytesConcat(t107,t111);_=t116;
t117:=uint8(44);_=t117;
t118:=SdfNativeBytesImport([]byte{t117});_=t118;
t119:=SdfNativeBytesConcat(t116,t118);_=t119;
t120:=uint8(34);_=t120;
t121:=uint8(101);_=t121;
t122:=uint8(110);_=t122;
t123:=uint8(100);_=t123;
t124:=uint8(34);_=t124;
t125:=uint8(58);_=t125;
t126:=SdfNativeBytesImport([]byte{t120,t121,t122,t123,t124,t125});_=t126;
t127:=SdfNativeBytesConcat(t119,t126);_=t127;
t128:=g174;_=t128;
t129:=t128.F1;_=t129;
t130:=sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_95(t129);_=t130;
var t131 SdfNativeBytes;_=t131;
if SdfTag(t130)=="ok" {
g177:=SdfNativeBytesUnbox(SdfGet(t130,0));_=g177;
t132:=g177;_=t132;
t131=t132;
} else if SdfTag(t130)=="err" {
g178:=func()string{x:=SdfGet(t130,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g178;
t133:=g178;_=t133;
t134:=SdfTextChecked(t133);_=t134;
t135:=SdfPack("err",[]*SdfValue{t134});_=t135;
return t135;
} else { panic(SdfTrap{}) };
t136:=SdfNativeBytesConcat(t127,t131);_=t136;
t137:=uint8(125);_=t137;
t138:=SdfNativeBytesImport([]byte{t137});_=t138;
t139:=SdfNativeBytesConcat(t136,t138);_=t139;
t95=t139;
} else if SdfTag(t94)=="none" {
t140:=uint8(110);_=t140;
t141:=uint8(117);_=t141;
t142:=uint8(108);_=t142;
t143:=uint8(108);_=t143;
t144:=SdfNativeBytesImport([]byte{t140,t141,t142,t143});_=t144;
t95=t144;
} else { panic(SdfTrap{}) };
t145:=SdfNativeBytesConcat(t90,t95);_=t145;
t146:=uint8(44);_=t146;
t147:=SdfNativeBytesImport([]byte{t146});_=t147;
t148:=SdfNativeBytesConcat(t145,t147);_=t148;
t149:=uint8(34);_=t149;
t150:=uint8(115);_=t150;
t151:=uint8(111);_=t151;
t152:=uint8(117);_=t152;
t153:=uint8(114);_=t153;
t154:=uint8(99);_=t154;
t155:=uint8(101);_=t155;
t156:=uint8(95);_=t156;
t157:=uint8(108);_=t157;
t158:=uint8(105);_=t158;
t159:=uint8(110);_=t159;
t160:=uint8(101);_=t160;
t161:=uint8(34);_=t161;
t162:=uint8(58);_=t162;
t163:=SdfNativeBytesImport([]byte{t149,t150,t151,t152,t153,t154,t155,t156,t157,t158,t159,t160,t161,t162});_=t163;
t164:=SdfNativeBytesConcat(t148,t163);_=t164;
t165:=g165;_=t165;
t166:=t165.F1;_=t166;
t167:=sdfOption3Box(t166);_=t167;
var t168 SdfNativeBytes;_=t168;
if SdfTag(t167)=="some" {
g179:=sdfRecord4Unbox(SdfGet(t167,0));_=g179;
t169:=g179;_=t169;
t170:=t169.F4;_=t170;
t171:=t170.Box();_=t171;
t172:=uint64(18446744073709551615);_=t172;
t173:=SdfFromUnsigned(uint64(t172),64);_=t173;
t174:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t171,t173);_=t174;
var t175 string;_=t175;
if SdfTag(t174)=="ok" {
g180:=func()string{x:=SdfGet(t174,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g180;
t176:=g180;_=t176;
t175=t176;
} else if SdfTag(t174)=="err" {
v181:=SdfGet(t174,0);_=v181;
t177:="invalid-text";_=t177;
t178:=SdfTextChecked(t177);_=t178;
t179:=SdfPack("err",[]*SdfValue{t178});_=t179;
return t179;
} else { panic(SdfTrap{}) };
t180:=sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t175);_=t180;
var t181 SdfNativeBytes;_=t181;
if SdfTag(t180)=="ok" {
g182:=SdfNativeBytesUnbox(SdfGet(t180,0));_=g182;
t182:=g182;_=t182;
t181=t182;
} else if SdfTag(t180)=="err" {
g183:=func()string{x:=SdfGet(t180,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g183;
t183:=g183;_=t183;
t184:=SdfTextChecked(t183);_=t184;
t185:=SdfPack("err",[]*SdfValue{t184});_=t185;
return t185;
} else { panic(SdfTrap{}) };
t168=t181;
} else if SdfTag(t167)=="none" {
t186:=uint8(110);_=t186;
t187:=uint8(117);_=t187;
t188:=uint8(108);_=t188;
t189:=uint8(108);_=t189;
t190:=SdfNativeBytesImport([]byte{t186,t187,t188,t189});_=t190;
t168=t190;
} else { panic(SdfTrap{}) };
t191:=SdfNativeBytesConcat(t164,t168);_=t191;
t192:=uint8(125);_=t192;
t193:=SdfNativeBytesImport([]byte{t192});_=t193;
t194:=SdfNativeBytesConcat(t191,t193);_=t194;
t195:=t194.Box();_=t195;
t196:=SdfPack("ok",[]*SdfValue{t195});_=t196;
return t196;
panic(SdfTrap{})
}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125(v185 *SdfValue,v186 *SdfValue) *SdfValue { return sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125(sdfRecord0Unbox(v185),sdfSequence6Unbox(v186)) }
func sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125(g185 sdfRecord0,g186 []sdfRecord9) *SdfValue {
// checked non-owning Go native execution
t0:=uint8(123);_=t0;
t1:=SdfNativeBytesImport([]byte{t0});_=t1;
t2:=uint8(34);_=t2;
t3:=uint8(110);_=t3;
t4:=uint8(97);_=t4;
t5:=uint8(109);_=t5;
t6:=uint8(101);_=t6;
t7:=uint8(34);_=t7;
t8:=uint8(58);_=t8;
t9:=SdfNativeBytesImport([]byte{t2,t3,t4,t5,t6,t7,t8});_=t9;
t10:=SdfNativeBytesConcat(t1,t9);_=t10;
t11:=g185;_=t11;
t12:=t11.F0;_=t12;
t13:=sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t12);_=t13;
var t14 SdfNativeBytes;_=t14;
if SdfTag(t13)=="ok" {
g187:=SdfNativeBytesUnbox(SdfGet(t13,0));_=g187;
t15:=g187;_=t15;
t14=t15;
} else if SdfTag(t13)=="err" {
g188:=func()string{x:=SdfGet(t13,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g188;
t16:=g188;_=t16;
t17:=SdfTextChecked(t16);_=t17;
t18:=SdfPack("err",[]*SdfValue{t17});_=t18;
return t18;
} else { panic(SdfTrap{}) };
t19:=SdfNativeBytesConcat(t10,t14);_=t19;
t20:=uint8(44);_=t20;
t21:=SdfNativeBytesImport([]byte{t20});_=t21;
t22:=SdfNativeBytesConcat(t19,t21);_=t22;
t23:=uint8(34);_=t23;
t24:=uint8(118);_=t24;
t25:=uint8(97);_=t25;
t26:=uint8(108);_=t26;
t27:=uint8(117);_=t27;
t28:=uint8(101);_=t28;
t29:=uint8(34);_=t29;
t30:=uint8(58);_=t30;
t31:=SdfNativeBytesImport([]byte{t23,t24,t25,t26,t27,t28,t29,t30});_=t31;
t32:=SdfNativeBytesConcat(t22,t31);_=t32;
t33:=g185;_=t33;
t34:=t33.F1;_=t34;
t35:=sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t34);_=t35;
var t36 SdfNativeBytes;_=t36;
if SdfTag(t35)=="ok" {
g189:=SdfNativeBytesUnbox(SdfGet(t35,0));_=g189;
t37:=g189;_=t37;
t36=t37;
} else if SdfTag(t35)=="err" {
g190:=func()string{x:=SdfGet(t35,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g190;
t38:=g190;_=t38;
t39:=SdfTextChecked(t38);_=t39;
t40:=SdfPack("err",[]*SdfValue{t39});_=t40;
return t40;
} else { panic(SdfTrap{}) };
t41:=SdfNativeBytesConcat(t32,t36);_=t41;
t42:=uint8(125);_=t42;
t43:=SdfNativeBytesImport([]byte{t42});_=t43;
t44:=SdfNativeBytesConcat(t41,t43);_=t44;
t45:=t44.Box();_=t45;
t46:=SdfPack("ok",[]*SdfValue{t45});_=t46;
return t46;
panic(SdfTrap{})
}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(v192 *SdfValue,v193 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v192=SdfKeep(entry,v192);
v193=SdfKeep(entry,v193);
return SdfKeep(entry,SdfScope(func(t0 *SdfFrame)*SdfValue{
t127:=SdfKeep(t0,SdfScope(func(t1 *SdfFrame)*SdfValue{
t126:=SdfKeep(t1,SdfScope(func(t2 *SdfFrame)*SdfValue{
t123:=SdfKeep(t2,SdfScope(func(t3 *SdfFrame)*SdfValue{
t84:=SdfKeep(t3,SdfScope(func(t4 *SdfFrame)*SdfValue{
t70:=SdfKeep(t4,SdfScope(func(t5 *SdfFrame)*SdfValue{
t67:=SdfKeep(t5,SdfScope(func(t6 *SdfFrame)*SdfValue{
t46:=SdfKeep(t6,SdfScope(func(t7 *SdfFrame)*SdfValue{
t38:=SdfKeep(t7,SdfScope(func(t8 *SdfFrame)*SdfValue{
t35:=SdfKeep(t8,SdfScope(func(t9 *SdfFrame)*SdfValue{
t10:=SdfFromUnsigned(123,8);_=t10;
t11:=SdfBytes([]*SdfValue{t10});_=t11;
t12:=SdfFromUnsigned(34,8);_=t12;
t13:=SdfFromUnsigned(102,8);_=t13;
t14:=SdfFromUnsigned(97,8);_=t14;
t15:=SdfFromUnsigned(108,8);_=t15;
t16:=SdfFromUnsigned(108,8);_=t16;
t17:=SdfFromUnsigned(98,8);_=t17;
t18:=SdfFromUnsigned(97,8);_=t18;
t19:=SdfFromUnsigned(99,8);_=t19;
t20:=SdfFromUnsigned(107,8);_=t20;
t21:=SdfFromUnsigned(34,8);_=t21;
t22:=SdfFromUnsigned(58,8);_=t22;
t23:=SdfBytes([]*SdfValue{t12,t13,t14,t15,t16,t17,t18,t19,t20,t21,t22});_=t23;
t24:=SdfConcatBytes(t11,t23);_=t24;
t34:=SdfKeep(t9,SdfScope(func(t25 *SdfFrame)*SdfValue{
t26:=v192;_=t26;
t27:=SdfGet(t26,0);_=t27;
t28:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t27);_=t28;
if SdfTag(t28)=="ok"{return SdfScope(func(t29 *SdfFrame)*SdfValue{
v194:=SdfKeep(t29,SdfMove(SdfGet(t28,0)));_=v194;
t30:=v194;_=t30;
return t30;
});}
if SdfTag(t28)=="err"{return SdfScope(func(t31 *SdfFrame)*SdfValue{
v195:=SdfKeep(t31,SdfMove(SdfGet(t28,0)));_=v195;
t32:=v195;_=t32;
t33:=SdfPack("err", []*SdfValue{t32});_=t33;
SdfExit("return",0,t33);
return SdfUnit();
});}
return SdfFail();
}));_=t34;
return SdfConcatBytes(t24,t34);
}));_=t35;
t36:=SdfFromUnsigned(44,8);_=t36;
t37:=SdfBytes([]*SdfValue{t36});_=t37;
return SdfConcatBytes(t35,t37);
}));_=t38;
t39:=SdfFromUnsigned(34,8);_=t39;
t40:=SdfFromUnsigned(107,8);_=t40;
t41:=SdfFromUnsigned(101,8);_=t41;
t42:=SdfFromUnsigned(121,8);_=t42;
t43:=SdfFromUnsigned(34,8);_=t43;
t44:=SdfFromUnsigned(58,8);_=t44;
t45:=SdfBytes([]*SdfValue{t39,t40,t41,t42,t43,t44});_=t45;
return SdfConcatBytes(t38,t45);
}));_=t46;
t66:=SdfKeep(t6,SdfScope(func(t47 *SdfFrame)*SdfValue{
t48:=v192;_=t48;
t49:=SdfGet(t48,1);_=t49;
if SdfTag(t49)=="some"{return SdfScope(func(t50 *SdfFrame)*SdfValue{
v196:=SdfKeep(t50,SdfMove(SdfGet(t49,0)));_=v196;
t59:=SdfKeep(t50,SdfScope(func(t51 *SdfFrame)*SdfValue{
t52:=v196;_=t52;
t53:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t52);_=t53;
if SdfTag(t53)=="ok"{return SdfScope(func(t54 *SdfFrame)*SdfValue{
v197:=SdfKeep(t54,SdfMove(SdfGet(t53,0)));_=v197;
t55:=v197;_=t55;
return t55;
});}
if SdfTag(t53)=="err"{return SdfScope(func(t56 *SdfFrame)*SdfValue{
v198:=SdfKeep(t56,SdfMove(SdfGet(t53,0)));_=v198;
t57:=v198;_=t57;
t58:=SdfPack("err", []*SdfValue{t57});_=t58;
SdfExit("return",0,t58);
return SdfUnit();
});}
return SdfFail();
}));_=t59;
return t59;
});}
if SdfTag(t49)=="none"{return SdfScope(func(t60 *SdfFrame)*SdfValue{
t61:=SdfFromUnsigned(110,8);_=t61;
t62:=SdfFromUnsigned(117,8);_=t62;
t63:=SdfFromUnsigned(108,8);_=t63;
t64:=SdfFromUnsigned(108,8);_=t64;
t65:=SdfBytes([]*SdfValue{t61,t62,t63,t64});_=t65;
return t65;
});}
return SdfFail();
}));_=t66;
return SdfConcatBytes(t46,t66);
}));_=t67;
t68:=SdfFromUnsigned(44,8);_=t68;
t69:=SdfBytes([]*SdfValue{t68});_=t69;
return SdfConcatBytes(t67,t69);
}));_=t70;
t71:=SdfFromUnsigned(34,8);_=t71;
t72:=SdfFromUnsigned(97,8);_=t72;
t73:=SdfFromUnsigned(114,8);_=t73;
t74:=SdfFromUnsigned(103,8);_=t74;
t75:=SdfFromUnsigned(117,8);_=t75;
t76:=SdfFromUnsigned(109,8);_=t76;
t77:=SdfFromUnsigned(101,8);_=t77;
t78:=SdfFromUnsigned(110,8);_=t78;
t79:=SdfFromUnsigned(116,8);_=t79;
t80:=SdfFromUnsigned(115,8);_=t80;
t81:=SdfFromUnsigned(34,8);_=t81;
t82:=SdfFromUnsigned(58,8);_=t82;
t83:=SdfBytes([]*SdfValue{t71,t72,t73,t74,t75,t76,t77,t78,t79,t80,t81,t82});_=t83;
return SdfConcatBytes(t70,t83);
}));_=t84;
t122:=SdfKeep(t3,SdfScope(func(t85 *SdfFrame)*SdfValue{
return SdfScope(func(t86 *SdfFrame)*SdfValue{
t87:=SdfFromUnsigned(91,8);_=t87;
t88:=SdfBytes([]*SdfValue{t87});_=t88;
v199:=SdfKeep(t86,SdfMove(t88));_=v199;
t89:=SdfBool(true);_=t89;
v202:=SdfKeep(t86,SdfMove(t89));_=v202;
t90:=v192;_=t90;
t91:=SdfGet(t90,2);_=t91;
SdfEach(t91,201,func(t92 *SdfValue)*SdfValue{
return SdfScope(func(t93 *SdfFrame)*SdfValue{
v200:=SdfKeep(t93,SdfMove(t92));_=v200;
t116:=SdfKeep(t93,SdfScope(func(t94 *SdfFrame)*SdfValue{
t105:=SdfKeep(t94,SdfScope(func(t95 *SdfFrame)*SdfValue{
t96:=v199;_=t96;
t104:=SdfKeep(t95,SdfScope(func(t97 *SdfFrame)*SdfValue{
t98:=v202;_=t98;
if SdfTest(t98){return SdfScope(func(t99 *SdfFrame)*SdfValue{
t100:=SdfBytes([]*SdfValue{});_=t100;
return t100;
});}
return SdfScope(func(t101 *SdfFrame)*SdfValue{
t102:=SdfFromUnsigned(44,8);_=t102;
t103:=SdfBytes([]*SdfValue{t102});_=t103;
return t103;
});
}));_=t104;
return SdfConcatBytes(t96,t104);
}));_=t105;
t115:=SdfKeep(t94,SdfScope(func(t106 *SdfFrame)*SdfValue{
t107:=v200;_=t107;
t108:=v193;_=t108;
t109:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_125(t107,t108);_=t109;
if SdfTag(t109)=="ok"{return SdfScope(func(t110 *SdfFrame)*SdfValue{
v203:=SdfKeep(t110,SdfMove(SdfGet(t109,0)));_=v203;
t111:=v203;_=t111;
return t111;
});}
if SdfTag(t109)=="err"{return SdfScope(func(t112 *SdfFrame)*SdfValue{
v204:=SdfKeep(t112,SdfMove(SdfGet(t109,0)));_=v204;
t113:=v204;_=t113;
t114:=SdfPack("err", []*SdfValue{t113});_=t114;
SdfExit("return",0,t114);
return SdfUnit();
});}
return SdfFail();
}));_=t115;
return SdfConcatBytes(t105,t115);
}));_=t116;
v199=t116;
t117:=SdfBool(false);_=t117;
v202=t117;
return SdfUnit();
});
});
t118:=v199;_=t118;
t119:=SdfFromUnsigned(93,8);_=t119;
t120:=SdfBytes([]*SdfValue{t119});_=t120;
t121:=SdfConcatBytes(t118,t120);_=t121;
return t121;
});
}));_=t122;
return SdfConcatBytes(t84,t122);
}));_=t123;
t124:=SdfFromUnsigned(125,8);_=t124;
t125:=SdfBytes([]*SdfValue{t124});_=t125;
return SdfConcatBytes(t123,t125);
}));_=t126;
return SdfPack("ok", []*SdfValue{t126});
}));_=t127;
return t127;
}));
});
});}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146(v206 *SdfValue,v207 *SdfValue) *SdfValue { return sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146(sdfRecord5Unbox(v206),sdfSequence6Unbox(v207)) }
func sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146(g206 sdfRecord5,g207 []sdfRecord9) *SdfValue {
// checked non-owning Go native execution
t0:=uint8(123);_=t0;
t1:=SdfNativeBytesImport([]byte{t0});_=t1;
t2:=uint8(34);_=t2;
t3:=uint8(108);_=t3;
t4:=uint8(111);_=t4;
t5:=uint8(99);_=t5;
t6:=uint8(97);_=t6;
t7:=uint8(116);_=t7;
t8:=uint8(105);_=t8;
t9:=uint8(111);_=t9;
t10:=uint8(110);_=t10;
t11:=uint8(34);_=t11;
t12:=uint8(58);_=t12;
t13:=SdfNativeBytesImport([]byte{t2,t3,t4,t5,t6,t7,t8,t9,t10,t11,t12});_=t13;
t14:=SdfNativeBytesConcat(t1,t13);_=t14;
t15:=g206;_=t15;
t16:=t15.F0;_=t16;
t17:=g207;_=t17;
t18:=sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(t16,t17);_=t18;
var t19 SdfNativeBytes;_=t19;
if SdfTag(t18)=="ok" {
g208:=SdfNativeBytesUnbox(SdfGet(t18,0));_=g208;
t20:=g208;_=t20;
t19=t20;
} else if SdfTag(t18)=="err" {
g209:=func()string{x:=SdfGet(t18,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g209;
t21:=g209;_=t21;
t22:=SdfTextChecked(t21);_=t22;
t23:=SdfPack("err",[]*SdfValue{t22});_=t23;
return t23;
} else { panic(SdfTrap{}) };
t24:=SdfNativeBytesConcat(t14,t19);_=t24;
t25:=uint8(44);_=t25;
t26:=SdfNativeBytesImport([]byte{t25});_=t26;
t27:=SdfNativeBytesConcat(t24,t26);_=t27;
t28:=uint8(34);_=t28;
t29:=uint8(109);_=t29;
t30:=uint8(101);_=t30;
t31:=uint8(115);_=t31;
t32:=uint8(115);_=t32;
t33:=uint8(97);_=t33;
t34:=uint8(103);_=t34;
t35:=uint8(101);_=t35;
t36:=uint8(34);_=t36;
t37:=uint8(58);_=t37;
t38:=SdfNativeBytesImport([]byte{t28,t29,t30,t31,t32,t33,t34,t35,t36,t37});_=t38;
t39:=SdfNativeBytesConcat(t27,t38);_=t39;
t40:=g206;_=t40;
t41:=t40.F1;_=t41;
t42:=sdfOption1Box(t41);_=t42;
var t43 SdfNativeBytes;_=t43;
if SdfTag(t42)=="some" {
g210:=sdfRecord1Unbox(SdfGet(t42,0));_=g210;
t44:=g210;_=t44;
t45:=sdfRecord1Box(t44);_=t45;
t46:=g207;_=t46;
t47:=sdfSequence6Box(t46);_=t47;
t48:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t45,t47);_=t48;
var t49 SdfNativeBytes;_=t49;
if SdfTag(t48)=="ok" {
g211:=SdfNativeBytesUnbox(SdfGet(t48,0));_=g211;
t50:=g211;_=t50;
t49=t50;
} else if SdfTag(t48)=="err" {
g212:=func()string{x:=SdfGet(t48,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g212;
t51:=g212;_=t51;
t52:=SdfTextChecked(t51);_=t52;
t53:=SdfPack("err",[]*SdfValue{t52});_=t53;
return t53;
} else { panic(SdfTrap{}) };
t43=t49;
} else if SdfTag(t42)=="none" {
t54:=uint8(110);_=t54;
t55:=uint8(117);_=t55;
t56:=uint8(108);_=t56;
t57:=uint8(108);_=t57;
t58:=SdfNativeBytesImport([]byte{t54,t55,t56,t57});_=t58;
t43=t58;
} else { panic(SdfTrap{}) };
t59:=SdfNativeBytesConcat(t39,t43);_=t59;
t60:=uint8(125);_=t60;
t61:=SdfNativeBytesImport([]byte{t60});_=t61;
t62:=SdfNativeBytesConcat(t59,t61);_=t62;
t63:=t62.Box();_=t63;
t64:=SdfPack("ok",[]*SdfValue{t63});_=t64;
return t64;
panic(SdfTrap{})
}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154(v214 *SdfValue,v215 *SdfValue) *SdfValue { return sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154(sdfRecord6Unbox(v214),sdfSequence6Unbox(v215)) }
func sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154(g214 sdfRecord6,g215 []sdfRecord9) *SdfValue {
// checked non-owning Go native execution
t0:=uint8(123);_=t0;
t1:=SdfNativeBytesImport([]byte{t0});_=t1;
t2:=uint8(34);_=t2;
t3:=uint8(108);_=t3;
t4:=uint8(111);_=t4;
t5:=uint8(99);_=t5;
t6:=uint8(97);_=t6;
t7:=uint8(116);_=t7;
t8:=uint8(105);_=t8;
t9:=uint8(111);_=t9;
t10:=uint8(110);_=t10;
t11:=uint8(34);_=t11;
t12:=uint8(58);_=t12;
t13:=SdfNativeBytesImport([]byte{t2,t3,t4,t5,t6,t7,t8,t9,t10,t11,t12});_=t13;
t14:=SdfNativeBytesConcat(t1,t13);_=t14;
t15:=g214;_=t15;
t16:=t15.F0;_=t16;
t17:=g215;_=t17;
t18:=sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(t16,t17);_=t18;
var t19 SdfNativeBytes;_=t19;
if SdfTag(t18)=="ok" {
g216:=SdfNativeBytesUnbox(SdfGet(t18,0));_=g216;
t20:=g216;_=t20;
t19=t20;
} else if SdfTag(t18)=="err" {
g217:=func()string{x:=SdfGet(t18,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g217;
t21:=g217;_=t21;
t22:=SdfTextChecked(t21);_=t22;
t23:=SdfPack("err",[]*SdfValue{t22});_=t23;
return t23;
} else { panic(SdfTrap{}) };
t24:=SdfNativeBytesConcat(t14,t19);_=t24;
t25:=uint8(44);_=t25;
t26:=SdfNativeBytesImport([]byte{t25});_=t26;
t27:=SdfNativeBytesConcat(t24,t26);_=t27;
t28:=uint8(34);_=t28;
t29:=uint8(114);_=t29;
t30:=uint8(101);_=t30;
t31:=uint8(112);_=t31;
t32:=uint8(108);_=t32;
t33:=uint8(97);_=t33;
t34:=uint8(99);_=t34;
t35:=uint8(101);_=t35;
t36:=uint8(109);_=t36;
t37:=uint8(101);_=t37;
t38:=uint8(110);_=t38;
t39:=uint8(116);_=t39;
t40:=uint8(34);_=t40;
t41:=uint8(58);_=t41;
t42:=SdfNativeBytesImport([]byte{t28,t29,t30,t31,t32,t33,t34,t35,t36,t37,t38,t39,t40,t41});_=t42;
t43:=SdfNativeBytesConcat(t27,t42);_=t43;
t44:=g214;_=t44;
t45:=t44.F1;_=t45;
t46:=sdfNativesdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t45);_=t46;
var t47 SdfNativeBytes;_=t47;
if SdfTag(t46)=="ok" {
g218:=SdfNativeBytesUnbox(SdfGet(t46,0));_=g218;
t48:=g218;_=t48;
t47=t48;
} else if SdfTag(t46)=="err" {
g219:=func()string{x:=SdfGet(t46,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g219;
t49:=g219;_=t49;
t50:=SdfTextChecked(t49);_=t50;
t51:=SdfPack("err",[]*SdfValue{t50});_=t51;
return t51;
} else { panic(SdfTrap{}) };
t52:=SdfNativeBytesConcat(t43,t47);_=t52;
t53:=uint8(125);_=t53;
t54:=SdfNativeBytesImport([]byte{t53});_=t54;
t55:=SdfNativeBytesConcat(t52,t54);_=t55;
t56:=t55.Box();_=t56;
t57:=SdfPack("ok",[]*SdfValue{t56});_=t57;
return t57;
panic(SdfTrap{})
}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161(v221 *SdfValue,v222 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v221=SdfKeep(entry,v221);
v222=SdfKeep(entry,v222);
return SdfKeep(entry,SdfScope(func(t0 *SdfFrame)*SdfValue{
t88:=SdfKeep(t0,SdfScope(func(t1 *SdfFrame)*SdfValue{
t87:=SdfKeep(t1,SdfScope(func(t2 *SdfFrame)*SdfValue{
t84:=SdfKeep(t2,SdfScope(func(t3 *SdfFrame)*SdfValue{
t45:=SdfKeep(t3,SdfScope(func(t4 *SdfFrame)*SdfValue{
t35:=SdfKeep(t4,SdfScope(func(t5 *SdfFrame)*SdfValue{
t32:=SdfKeep(t5,SdfScope(func(t6 *SdfFrame)*SdfValue{
t7:=SdfFromUnsigned(123,8);_=t7;
t8:=SdfBytes([]*SdfValue{t7});_=t8;
t9:=SdfFromUnsigned(34,8);_=t9;
t10:=SdfFromUnsigned(109,8);_=t10;
t11:=SdfFromUnsigned(101,8);_=t11;
t12:=SdfFromUnsigned(115,8);_=t12;
t13:=SdfFromUnsigned(115,8);_=t13;
t14:=SdfFromUnsigned(97,8);_=t14;
t15:=SdfFromUnsigned(103,8);_=t15;
t16:=SdfFromUnsigned(101,8);_=t16;
t17:=SdfFromUnsigned(34,8);_=t17;
t18:=SdfFromUnsigned(58,8);_=t18;
t19:=SdfBytes([]*SdfValue{t9,t10,t11,t12,t13,t14,t15,t16,t17,t18});_=t19;
t20:=SdfConcatBytes(t8,t19);_=t20;
t31:=SdfKeep(t6,SdfScope(func(t21 *SdfFrame)*SdfValue{
t22:=v221;_=t22;
t23:=SdfGet(t22,0);_=t23;
t24:=v222;_=t24;
t25:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t23,t24);_=t25;
if SdfTag(t25)=="ok"{return SdfScope(func(t26 *SdfFrame)*SdfValue{
v223:=SdfKeep(t26,SdfMove(SdfGet(t25,0)));_=v223;
t27:=v223;_=t27;
return t27;
});}
if SdfTag(t25)=="err"{return SdfScope(func(t28 *SdfFrame)*SdfValue{
v224:=SdfKeep(t28,SdfMove(SdfGet(t25,0)));_=v224;
t29:=v224;_=t29;
t30:=SdfPack("err", []*SdfValue{t29});_=t30;
SdfExit("return",0,t30);
return SdfUnit();
});}
return SdfFail();
}));_=t31;
return SdfConcatBytes(t20,t31);
}));_=t32;
t33:=SdfFromUnsigned(44,8);_=t33;
t34:=SdfBytes([]*SdfValue{t33});_=t34;
return SdfConcatBytes(t32,t34);
}));_=t35;
t36:=SdfFromUnsigned(34,8);_=t36;
t37:=SdfFromUnsigned(101,8);_=t37;
t38:=SdfFromUnsigned(100,8);_=t38;
t39:=SdfFromUnsigned(105,8);_=t39;
t40:=SdfFromUnsigned(116,8);_=t40;
t41:=SdfFromUnsigned(115,8);_=t41;
t42:=SdfFromUnsigned(34,8);_=t42;
t43:=SdfFromUnsigned(58,8);_=t43;
t44:=SdfBytes([]*SdfValue{t36,t37,t38,t39,t40,t41,t42,t43});_=t44;
return SdfConcatBytes(t35,t44);
}));_=t45;
t83:=SdfKeep(t3,SdfScope(func(t46 *SdfFrame)*SdfValue{
return SdfScope(func(t47 *SdfFrame)*SdfValue{
t48:=SdfFromUnsigned(91,8);_=t48;
t49:=SdfBytes([]*SdfValue{t48});_=t49;
v225:=SdfKeep(t47,SdfMove(t49));_=v225;
t50:=SdfBool(true);_=t50;
v228:=SdfKeep(t47,SdfMove(t50));_=v228;
t51:=v221;_=t51;
t52:=SdfGet(t51,1);_=t52;
SdfEach(t52,227,func(t53 *SdfValue)*SdfValue{
return SdfScope(func(t54 *SdfFrame)*SdfValue{
v226:=SdfKeep(t54,SdfMove(t53));_=v226;
t77:=SdfKeep(t54,SdfScope(func(t55 *SdfFrame)*SdfValue{
t66:=SdfKeep(t55,SdfScope(func(t56 *SdfFrame)*SdfValue{
t57:=v225;_=t57;
t65:=SdfKeep(t56,SdfScope(func(t58 *SdfFrame)*SdfValue{
t59:=v228;_=t59;
if SdfTest(t59){return SdfScope(func(t60 *SdfFrame)*SdfValue{
t61:=SdfBytes([]*SdfValue{});_=t61;
return t61;
});}
return SdfScope(func(t62 *SdfFrame)*SdfValue{
t63:=SdfFromUnsigned(44,8);_=t63;
t64:=SdfBytes([]*SdfValue{t63});_=t64;
return t64;
});
}));_=t65;
return SdfConcatBytes(t57,t65);
}));_=t66;
t76:=SdfKeep(t55,SdfScope(func(t67 *SdfFrame)*SdfValue{
t68:=v226;_=t68;
t69:=v222;_=t69;
t70:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_154(t68,t69);_=t70;
if SdfTag(t70)=="ok"{return SdfScope(func(t71 *SdfFrame)*SdfValue{
v229:=SdfKeep(t71,SdfMove(SdfGet(t70,0)));_=v229;
t72:=v229;_=t72;
return t72;
});}
if SdfTag(t70)=="err"{return SdfScope(func(t73 *SdfFrame)*SdfValue{
v230:=SdfKeep(t73,SdfMove(SdfGet(t70,0)));_=v230;
t74:=v230;_=t74;
t75:=SdfPack("err", []*SdfValue{t74});_=t75;
SdfExit("return",0,t75);
return SdfUnit();
});}
return SdfFail();
}));_=t76;
return SdfConcatBytes(t66,t76);
}));_=t77;
v225=t77;
t78:=SdfBool(false);_=t78;
v228=t78;
return SdfUnit();
});
});
t79:=v225;_=t79;
t80:=SdfFromUnsigned(93,8);_=t80;
t81:=SdfBytes([]*SdfValue{t80});_=t81;
t82:=SdfConcatBytes(t79,t81);_=t82;
return t82;
});
}));_=t83;
return SdfConcatBytes(t45,t83);
}));_=t84;
t85:=SdfFromUnsigned(125,8);_=t85;
t86:=SdfBytes([]*SdfValue{t85});_=t86;
return SdfConcatBytes(t84,t86);
}));_=t87;
return SdfPack("ok", []*SdfValue{t87});
}));_=t88;
return t88;
}));
});
});}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172(v232 *SdfValue,v233 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v232=SdfKeep(entry,v232);
v233=SdfKeep(entry,v233);
return SdfKeep(entry,SdfScope(func(t0 *SdfFrame)*SdfValue{
t305:=SdfKeep(t0,SdfScope(func(t1 *SdfFrame)*SdfValue{
t304:=SdfKeep(t1,SdfScope(func(t2 *SdfFrame)*SdfValue{
t301:=SdfKeep(t2,SdfScope(func(t3 *SdfFrame)*SdfValue{
t262:=SdfKeep(t3,SdfScope(func(t4 *SdfFrame)*SdfValue{
t252:=SdfKeep(t4,SdfScope(func(t5 *SdfFrame)*SdfValue{
t249:=SdfKeep(t5,SdfScope(func(t6 *SdfFrame)*SdfValue{
t210:=SdfKeep(t6,SdfScope(func(t7 *SdfFrame)*SdfValue{
t200:=SdfKeep(t7,SdfScope(func(t8 *SdfFrame)*SdfValue{
t197:=SdfKeep(t8,SdfScope(func(t9 *SdfFrame)*SdfValue{
t158:=SdfKeep(t9,SdfScope(func(t10 *SdfFrame)*SdfValue{
t147:=SdfKeep(t10,SdfScope(func(t11 *SdfFrame)*SdfValue{
t144:=SdfKeep(t11,SdfScope(func(t12 *SdfFrame)*SdfValue{
t122:=SdfKeep(t12,SdfScope(func(t13 *SdfFrame)*SdfValue{
t110:=SdfKeep(t13,SdfScope(func(t14 *SdfFrame)*SdfValue{
t107:=SdfKeep(t14,SdfScope(func(t15 *SdfFrame)*SdfValue{
t95:=SdfKeep(t15,SdfScope(func(t16 *SdfFrame)*SdfValue{
t83:=SdfKeep(t16,SdfScope(func(t17 *SdfFrame)*SdfValue{
t80:=SdfKeep(t17,SdfScope(func(t18 *SdfFrame)*SdfValue{
t59:=SdfKeep(t18,SdfScope(func(t19 *SdfFrame)*SdfValue{
t50:=SdfKeep(t19,SdfScope(func(t20 *SdfFrame)*SdfValue{
t47:=SdfKeep(t20,SdfScope(func(t21 *SdfFrame)*SdfValue{
t22:=SdfFromUnsigned(123,8);_=t22;
t23:=SdfBytes([]*SdfValue{t22});_=t23;
t24:=SdfFromUnsigned(34,8);_=t24;
t25:=SdfFromUnsigned(115,8);_=t25;
t26:=SdfFromUnsigned(101,8);_=t26;
t27:=SdfFromUnsigned(118,8);_=t27;
t28:=SdfFromUnsigned(101,8);_=t28;
t29:=SdfFromUnsigned(114,8);_=t29;
t30:=SdfFromUnsigned(105,8);_=t30;
t31:=SdfFromUnsigned(116,8);_=t31;
t32:=SdfFromUnsigned(121,8);_=t32;
t33:=SdfFromUnsigned(34,8);_=t33;
t34:=SdfFromUnsigned(58,8);_=t34;
t35:=SdfBytes([]*SdfValue{t24,t25,t26,t27,t28,t29,t30,t31,t32,t33,t34});_=t35;
t36:=SdfConcatBytes(t23,t35);_=t36;
t46:=SdfKeep(t21,SdfScope(func(t37 *SdfFrame)*SdfValue{
t38:=v232;_=t38;
t39:=SdfGet(t38,0);_=t39;
t40:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t39);_=t40;
if SdfTag(t40)=="ok"{return SdfScope(func(t41 *SdfFrame)*SdfValue{
v234:=SdfKeep(t41,SdfMove(SdfGet(t40,0)));_=v234;
t42:=v234;_=t42;
return t42;
});}
if SdfTag(t40)=="err"{return SdfScope(func(t43 *SdfFrame)*SdfValue{
v235:=SdfKeep(t43,SdfMove(SdfGet(t40,0)));_=v235;
t44:=v235;_=t44;
t45:=SdfPack("err", []*SdfValue{t44});_=t45;
SdfExit("return",0,t45);
return SdfUnit();
});}
return SdfFail();
}));_=t46;
return SdfConcatBytes(t36,t46);
}));_=t47;
t48:=SdfFromUnsigned(44,8);_=t48;
t49:=SdfBytes([]*SdfValue{t48});_=t49;
return SdfConcatBytes(t47,t49);
}));_=t50;
t51:=SdfFromUnsigned(34,8);_=t51;
t52:=SdfFromUnsigned(99,8);_=t52;
t53:=SdfFromUnsigned(111,8);_=t53;
t54:=SdfFromUnsigned(100,8);_=t54;
t55:=SdfFromUnsigned(101,8);_=t55;
t56:=SdfFromUnsigned(34,8);_=t56;
t57:=SdfFromUnsigned(58,8);_=t57;
t58:=SdfBytes([]*SdfValue{t51,t52,t53,t54,t55,t56,t57});_=t58;
return SdfConcatBytes(t50,t58);
}));_=t59;
t79:=SdfKeep(t18,SdfScope(func(t60 *SdfFrame)*SdfValue{
t61:=v232;_=t61;
t62:=SdfGet(t61,1);_=t62;
if SdfTag(t62)=="some"{return SdfScope(func(t63 *SdfFrame)*SdfValue{
v236:=SdfKeep(t63,SdfMove(SdfGet(t62,0)));_=v236;
t72:=SdfKeep(t63,SdfScope(func(t64 *SdfFrame)*SdfValue{
t65:=v236;_=t65;
t66:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t65);_=t66;
if SdfTag(t66)=="ok"{return SdfScope(func(t67 *SdfFrame)*SdfValue{
v237:=SdfKeep(t67,SdfMove(SdfGet(t66,0)));_=v237;
t68:=v237;_=t68;
return t68;
});}
if SdfTag(t66)=="err"{return SdfScope(func(t69 *SdfFrame)*SdfValue{
v238:=SdfKeep(t69,SdfMove(SdfGet(t66,0)));_=v238;
t70:=v238;_=t70;
t71:=SdfPack("err", []*SdfValue{t70});_=t71;
SdfExit("return",0,t71);
return SdfUnit();
});}
return SdfFail();
}));_=t72;
return t72;
});}
if SdfTag(t62)=="none"{return SdfScope(func(t73 *SdfFrame)*SdfValue{
t74:=SdfFromUnsigned(110,8);_=t74;
t75:=SdfFromUnsigned(117,8);_=t75;
t76:=SdfFromUnsigned(108,8);_=t76;
t77:=SdfFromUnsigned(108,8);_=t77;
t78:=SdfBytes([]*SdfValue{t74,t75,t76,t77});_=t78;
return t78;
});}
return SdfFail();
}));_=t79;
return SdfConcatBytes(t59,t79);
}));_=t80;
t81:=SdfFromUnsigned(44,8);_=t81;
t82:=SdfBytes([]*SdfValue{t81});_=t82;
return SdfConcatBytes(t80,t82);
}));_=t83;
t84:=SdfFromUnsigned(34,8);_=t84;
t85:=SdfFromUnsigned(109,8);_=t85;
t86:=SdfFromUnsigned(101,8);_=t86;
t87:=SdfFromUnsigned(115,8);_=t87;
t88:=SdfFromUnsigned(115,8);_=t88;
t89:=SdfFromUnsigned(97,8);_=t89;
t90:=SdfFromUnsigned(103,8);_=t90;
t91:=SdfFromUnsigned(101,8);_=t91;
t92:=SdfFromUnsigned(34,8);_=t92;
t93:=SdfFromUnsigned(58,8);_=t93;
t94:=SdfBytes([]*SdfValue{t84,t85,t86,t87,t88,t89,t90,t91,t92,t93});_=t94;
return SdfConcatBytes(t83,t94);
}));_=t95;
t106:=SdfKeep(t15,SdfScope(func(t96 *SdfFrame)*SdfValue{
t97:=v232;_=t97;
t98:=SdfGet(t97,2);_=t98;
t99:=v233;_=t99;
t100:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t98,t99);_=t100;
if SdfTag(t100)=="ok"{return SdfScope(func(t101 *SdfFrame)*SdfValue{
v239:=SdfKeep(t101,SdfMove(SdfGet(t100,0)));_=v239;
t102:=v239;_=t102;
return t102;
});}
if SdfTag(t100)=="err"{return SdfScope(func(t103 *SdfFrame)*SdfValue{
v240:=SdfKeep(t103,SdfMove(SdfGet(t100,0)));_=v240;
t104:=v240;_=t104;
t105:=SdfPack("err", []*SdfValue{t104});_=t105;
SdfExit("return",0,t105);
return SdfUnit();
});}
return SdfFail();
}));_=t106;
return SdfConcatBytes(t95,t106);
}));_=t107;
t108:=SdfFromUnsigned(44,8);_=t108;
t109:=SdfBytes([]*SdfValue{t108});_=t109;
return SdfConcatBytes(t107,t109);
}));_=t110;
t111:=SdfFromUnsigned(34,8);_=t111;
t112:=SdfFromUnsigned(112,8);_=t112;
t113:=SdfFromUnsigned(114,8);_=t113;
t114:=SdfFromUnsigned(105,8);_=t114;
t115:=SdfFromUnsigned(109,8);_=t115;
t116:=SdfFromUnsigned(97,8);_=t116;
t117:=SdfFromUnsigned(114,8);_=t117;
t118:=SdfFromUnsigned(121,8);_=t118;
t119:=SdfFromUnsigned(34,8);_=t119;
t120:=SdfFromUnsigned(58,8);_=t120;
t121:=SdfBytes([]*SdfValue{t111,t112,t113,t114,t115,t116,t117,t118,t119,t120});_=t121;
return SdfConcatBytes(t110,t121);
}));_=t122;
t143:=SdfKeep(t12,SdfScope(func(t123 *SdfFrame)*SdfValue{
t124:=v232;_=t124;
t125:=SdfGet(t124,3);_=t125;
if SdfTag(t125)=="some"{return SdfScope(func(t126 *SdfFrame)*SdfValue{
v241:=SdfKeep(t126,SdfMove(SdfGet(t125,0)));_=v241;
t136:=SdfKeep(t126,SdfScope(func(t127 *SdfFrame)*SdfValue{
t128:=v241;_=t128;
t129:=v233;_=t129;
t130:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_103(t128,t129);_=t130;
if SdfTag(t130)=="ok"{return SdfScope(func(t131 *SdfFrame)*SdfValue{
v242:=SdfKeep(t131,SdfMove(SdfGet(t130,0)));_=v242;
t132:=v242;_=t132;
return t132;
});}
if SdfTag(t130)=="err"{return SdfScope(func(t133 *SdfFrame)*SdfValue{
v243:=SdfKeep(t133,SdfMove(SdfGet(t130,0)));_=v243;
t134:=v243;_=t134;
t135:=SdfPack("err", []*SdfValue{t134});_=t135;
SdfExit("return",0,t135);
return SdfUnit();
});}
return SdfFail();
}));_=t136;
return t136;
});}
if SdfTag(t125)=="none"{return SdfScope(func(t137 *SdfFrame)*SdfValue{
t138:=SdfFromUnsigned(110,8);_=t138;
t139:=SdfFromUnsigned(117,8);_=t139;
t140:=SdfFromUnsigned(108,8);_=t140;
t141:=SdfFromUnsigned(108,8);_=t141;
t142:=SdfBytes([]*SdfValue{t138,t139,t140,t141});_=t142;
return t142;
});}
return SdfFail();
}));_=t143;
return SdfConcatBytes(t122,t143);
}));_=t144;
t145:=SdfFromUnsigned(44,8);_=t145;
t146:=SdfBytes([]*SdfValue{t145});_=t146;
return SdfConcatBytes(t144,t146);
}));_=t147;
t148:=SdfFromUnsigned(34,8);_=t148;
t149:=SdfFromUnsigned(108,8);_=t149;
t150:=SdfFromUnsigned(97,8);_=t150;
t151:=SdfFromUnsigned(98,8);_=t151;
t152:=SdfFromUnsigned(101,8);_=t152;
t153:=SdfFromUnsigned(108,8);_=t153;
t154:=SdfFromUnsigned(115,8);_=t154;
t155:=SdfFromUnsigned(34,8);_=t155;
t156:=SdfFromUnsigned(58,8);_=t156;
t157:=SdfBytes([]*SdfValue{t148,t149,t150,t151,t152,t153,t154,t155,t156});_=t157;
return SdfConcatBytes(t147,t157);
}));_=t158;
t196:=SdfKeep(t9,SdfScope(func(t159 *SdfFrame)*SdfValue{
return SdfScope(func(t160 *SdfFrame)*SdfValue{
t161:=SdfFromUnsigned(91,8);_=t161;
t162:=SdfBytes([]*SdfValue{t161});_=t162;
v244:=SdfKeep(t160,SdfMove(t162));_=v244;
t163:=SdfBool(true);_=t163;
v247:=SdfKeep(t160,SdfMove(t163));_=v247;
t164:=v232;_=t164;
t165:=SdfGet(t164,4);_=t165;
SdfEach(t165,246,func(t166 *SdfValue)*SdfValue{
return SdfScope(func(t167 *SdfFrame)*SdfValue{
v245:=SdfKeep(t167,SdfMove(t166));_=v245;
t190:=SdfKeep(t167,SdfScope(func(t168 *SdfFrame)*SdfValue{
t179:=SdfKeep(t168,SdfScope(func(t169 *SdfFrame)*SdfValue{
t170:=v244;_=t170;
t178:=SdfKeep(t169,SdfScope(func(t171 *SdfFrame)*SdfValue{
t172:=v247;_=t172;
if SdfTest(t172){return SdfScope(func(t173 *SdfFrame)*SdfValue{
t174:=SdfBytes([]*SdfValue{});_=t174;
return t174;
});}
return SdfScope(func(t175 *SdfFrame)*SdfValue{
t176:=SdfFromUnsigned(44,8);_=t176;
t177:=SdfBytes([]*SdfValue{t176});_=t177;
return t177;
});
}));_=t178;
return SdfConcatBytes(t170,t178);
}));_=t179;
t189:=SdfKeep(t168,SdfScope(func(t180 *SdfFrame)*SdfValue{
t181:=v245;_=t181;
t182:=v233;_=t182;
t183:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_146(t181,t182);_=t183;
if SdfTag(t183)=="ok"{return SdfScope(func(t184 *SdfFrame)*SdfValue{
v248:=SdfKeep(t184,SdfMove(SdfGet(t183,0)));_=v248;
t185:=v248;_=t185;
return t185;
});}
if SdfTag(t183)=="err"{return SdfScope(func(t186 *SdfFrame)*SdfValue{
v249:=SdfKeep(t186,SdfMove(SdfGet(t183,0)));_=v249;
t187:=v249;_=t187;
t188:=SdfPack("err", []*SdfValue{t187});_=t188;
SdfExit("return",0,t188);
return SdfUnit();
});}
return SdfFail();
}));_=t189;
return SdfConcatBytes(t179,t189);
}));_=t190;
v244=t190;
t191:=SdfBool(false);_=t191;
v247=t191;
return SdfUnit();
});
});
t192:=v244;_=t192;
t193:=SdfFromUnsigned(93,8);_=t193;
t194:=SdfBytes([]*SdfValue{t193});_=t194;
t195:=SdfConcatBytes(t192,t194);_=t195;
return t195;
});
}));_=t196;
return SdfConcatBytes(t158,t196);
}));_=t197;
t198:=SdfFromUnsigned(44,8);_=t198;
t199:=SdfBytes([]*SdfValue{t198});_=t199;
return SdfConcatBytes(t197,t199);
}));_=t200;
t201:=SdfFromUnsigned(34,8);_=t201;
t202:=SdfFromUnsigned(110,8);_=t202;
t203:=SdfFromUnsigned(111,8);_=t203;
t204:=SdfFromUnsigned(116,8);_=t204;
t205:=SdfFromUnsigned(101,8);_=t205;
t206:=SdfFromUnsigned(115,8);_=t206;
t207:=SdfFromUnsigned(34,8);_=t207;
t208:=SdfFromUnsigned(58,8);_=t208;
t209:=SdfBytes([]*SdfValue{t201,t202,t203,t204,t205,t206,t207,t208});_=t209;
return SdfConcatBytes(t200,t209);
}));_=t210;
t248:=SdfKeep(t6,SdfScope(func(t211 *SdfFrame)*SdfValue{
return SdfScope(func(t212 *SdfFrame)*SdfValue{
t213:=SdfFromUnsigned(91,8);_=t213;
t214:=SdfBytes([]*SdfValue{t213});_=t214;
v250:=SdfKeep(t212,SdfMove(t214));_=v250;
t215:=SdfBool(true);_=t215;
v253:=SdfKeep(t212,SdfMove(t215));_=v253;
t216:=v232;_=t216;
t217:=SdfGet(t216,5);_=t217;
SdfEach(t217,252,func(t218 *SdfValue)*SdfValue{
return SdfScope(func(t219 *SdfFrame)*SdfValue{
v251:=SdfKeep(t219,SdfMove(t218));_=v251;
t242:=SdfKeep(t219,SdfScope(func(t220 *SdfFrame)*SdfValue{
t231:=SdfKeep(t220,SdfScope(func(t221 *SdfFrame)*SdfValue{
t222:=v250;_=t222;
t230:=SdfKeep(t221,SdfScope(func(t223 *SdfFrame)*SdfValue{
t224:=v253;_=t224;
if SdfTest(t224){return SdfScope(func(t225 *SdfFrame)*SdfValue{
t226:=SdfBytes([]*SdfValue{});_=t226;
return t226;
});}
return SdfScope(func(t227 *SdfFrame)*SdfValue{
t228:=SdfFromUnsigned(44,8);_=t228;
t229:=SdfBytes([]*SdfValue{t228});_=t229;
return t229;
});
}));_=t230;
return SdfConcatBytes(t222,t230);
}));_=t231;
t241:=SdfKeep(t220,SdfScope(func(t232 *SdfFrame)*SdfValue{
t233:=v251;_=t233;
t234:=v233;_=t234;
t235:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_132(t233,t234);_=t235;
if SdfTag(t235)=="ok"{return SdfScope(func(t236 *SdfFrame)*SdfValue{
v254:=SdfKeep(t236,SdfMove(SdfGet(t235,0)));_=v254;
t237:=v254;_=t237;
return t237;
});}
if SdfTag(t235)=="err"{return SdfScope(func(t238 *SdfFrame)*SdfValue{
v255:=SdfKeep(t238,SdfMove(SdfGet(t235,0)));_=v255;
t239:=v255;_=t239;
t240:=SdfPack("err", []*SdfValue{t239});_=t240;
SdfExit("return",0,t240);
return SdfUnit();
});}
return SdfFail();
}));_=t241;
return SdfConcatBytes(t231,t241);
}));_=t242;
v250=t242;
t243:=SdfBool(false);_=t243;
v253=t243;
return SdfUnit();
});
});
t244:=v250;_=t244;
t245:=SdfFromUnsigned(93,8);_=t245;
t246:=SdfBytes([]*SdfValue{t245});_=t246;
t247:=SdfConcatBytes(t244,t246);_=t247;
return t247;
});
}));_=t248;
return SdfConcatBytes(t210,t248);
}));_=t249;
t250:=SdfFromUnsigned(44,8);_=t250;
t251:=SdfBytes([]*SdfValue{t250});_=t251;
return SdfConcatBytes(t249,t251);
}));_=t252;
t253:=SdfFromUnsigned(34,8);_=t253;
t254:=SdfFromUnsigned(102,8);_=t254;
t255:=SdfFromUnsigned(105,8);_=t255;
t256:=SdfFromUnsigned(120,8);_=t256;
t257:=SdfFromUnsigned(101,8);_=t257;
t258:=SdfFromUnsigned(115,8);_=t258;
t259:=SdfFromUnsigned(34,8);_=t259;
t260:=SdfFromUnsigned(58,8);_=t260;
t261:=SdfBytes([]*SdfValue{t253,t254,t255,t256,t257,t258,t259,t260});_=t261;
return SdfConcatBytes(t252,t261);
}));_=t262;
t300:=SdfKeep(t3,SdfScope(func(t263 *SdfFrame)*SdfValue{
return SdfScope(func(t264 *SdfFrame)*SdfValue{
t265:=SdfFromUnsigned(91,8);_=t265;
t266:=SdfBytes([]*SdfValue{t265});_=t266;
v256:=SdfKeep(t264,SdfMove(t266));_=v256;
t267:=SdfBool(true);_=t267;
v259:=SdfKeep(t264,SdfMove(t267));_=v259;
t268:=v232;_=t268;
t269:=SdfGet(t268,6);_=t269;
SdfEach(t269,258,func(t270 *SdfValue)*SdfValue{
return SdfScope(func(t271 *SdfFrame)*SdfValue{
v257:=SdfKeep(t271,SdfMove(t270));_=v257;
t294:=SdfKeep(t271,SdfScope(func(t272 *SdfFrame)*SdfValue{
t283:=SdfKeep(t272,SdfScope(func(t273 *SdfFrame)*SdfValue{
t274:=v256;_=t274;
t282:=SdfKeep(t273,SdfScope(func(t275 *SdfFrame)*SdfValue{
t276:=v259;_=t276;
if SdfTest(t276){return SdfScope(func(t277 *SdfFrame)*SdfValue{
t278:=SdfBytes([]*SdfValue{});_=t278;
return t278;
});}
return SdfScope(func(t279 *SdfFrame)*SdfValue{
t280:=SdfFromUnsigned(44,8);_=t280;
t281:=SdfBytes([]*SdfValue{t280});_=t281;
return t281;
});
}));_=t282;
return SdfConcatBytes(t274,t282);
}));_=t283;
t293:=SdfKeep(t272,SdfScope(func(t284 *SdfFrame)*SdfValue{
t285:=v257;_=t285;
t286:=v233;_=t286;
t287:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_161(t285,t286);_=t287;
if SdfTag(t287)=="ok"{return SdfScope(func(t288 *SdfFrame)*SdfValue{
v260:=SdfKeep(t288,SdfMove(SdfGet(t287,0)));_=v260;
t289:=v260;_=t289;
return t289;
});}
if SdfTag(t287)=="err"{return SdfScope(func(t290 *SdfFrame)*SdfValue{
v261:=SdfKeep(t290,SdfMove(SdfGet(t287,0)));_=v261;
t291:=v261;_=t291;
t292:=SdfPack("err", []*SdfValue{t291});_=t292;
SdfExit("return",0,t292);
return SdfUnit();
});}
return SdfFail();
}));_=t293;
return SdfConcatBytes(t283,t293);
}));_=t294;
v256=t294;
t295:=SdfBool(false);_=t295;
v259=t295;
return SdfUnit();
});
});
t296:=v256;_=t296;
t297:=SdfFromUnsigned(93,8);_=t297;
t298:=SdfBytes([]*SdfValue{t297});_=t298;
t299:=SdfConcatBytes(t296,t298);_=t299;
return t299;
});
}));_=t300;
return SdfConcatBytes(t262,t300);
}));_=t301;
t302:=SdfFromUnsigned(125,8);_=t302;
t303:=SdfBytes([]*SdfValue{t302});_=t303;
return SdfConcatBytes(t301,t303);
}));_=t304;
return SdfPack("ok", []*SdfValue{t304});
}));_=t305;
return t305;
}));
});
});}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203(v263 *SdfValue,v264 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v263=SdfKeep(entry,v263);
v264=SdfKeep(entry,v264);
return SdfKeep(entry,SdfScope(func(t0 *SdfFrame)*SdfValue{
t64:=SdfKeep(t0,SdfScope(func(t1 *SdfFrame)*SdfValue{
t63:=SdfKeep(t1,SdfScope(func(t2 *SdfFrame)*SdfValue{
t60:=SdfKeep(t2,SdfScope(func(t3 *SdfFrame)*SdfValue{
t4:=SdfFromUnsigned(123,8);_=t4;
t5:=SdfBytes([]*SdfValue{t4});_=t5;
t6:=SdfFromUnsigned(34,8);_=t6;
t7:=SdfFromUnsigned(100,8);_=t7;
t8:=SdfFromUnsigned(105,8);_=t8;
t9:=SdfFromUnsigned(97,8);_=t9;
t10:=SdfFromUnsigned(103,8);_=t10;
t11:=SdfFromUnsigned(110,8);_=t11;
t12:=SdfFromUnsigned(111,8);_=t12;
t13:=SdfFromUnsigned(115,8);_=t13;
t14:=SdfFromUnsigned(116,8);_=t14;
t15:=SdfFromUnsigned(105,8);_=t15;
t16:=SdfFromUnsigned(99,8);_=t16;
t17:=SdfFromUnsigned(115,8);_=t17;
t18:=SdfFromUnsigned(34,8);_=t18;
t19:=SdfFromUnsigned(58,8);_=t19;
t20:=SdfBytes([]*SdfValue{t6,t7,t8,t9,t10,t11,t12,t13,t14,t15,t16,t17,t18,t19});_=t20;
t21:=SdfConcatBytes(t5,t20);_=t21;
t59:=SdfKeep(t3,SdfScope(func(t22 *SdfFrame)*SdfValue{
return SdfScope(func(t23 *SdfFrame)*SdfValue{
t24:=SdfFromUnsigned(91,8);_=t24;
t25:=SdfBytes([]*SdfValue{t24});_=t25;
v265:=SdfKeep(t23,SdfMove(t25));_=v265;
t26:=SdfBool(true);_=t26;
v268:=SdfKeep(t23,SdfMove(t26));_=v268;
t27:=v263;_=t27;
t28:=SdfGet(t27,0);_=t28;
SdfEach(t28,267,func(t29 *SdfValue)*SdfValue{
return SdfScope(func(t30 *SdfFrame)*SdfValue{
v266:=SdfKeep(t30,SdfMove(t29));_=v266;
t53:=SdfKeep(t30,SdfScope(func(t31 *SdfFrame)*SdfValue{
t42:=SdfKeep(t31,SdfScope(func(t32 *SdfFrame)*SdfValue{
t33:=v265;_=t33;
t41:=SdfKeep(t32,SdfScope(func(t34 *SdfFrame)*SdfValue{
t35:=v268;_=t35;
if SdfTest(t35){return SdfScope(func(t36 *SdfFrame)*SdfValue{
t37:=SdfBytes([]*SdfValue{});_=t37;
return t37;
});}
return SdfScope(func(t38 *SdfFrame)*SdfValue{
t39:=SdfFromUnsigned(44,8);_=t39;
t40:=SdfBytes([]*SdfValue{t39});_=t40;
return t40;
});
}));_=t41;
return SdfConcatBytes(t33,t41);
}));_=t42;
t52:=SdfKeep(t31,SdfScope(func(t43 *SdfFrame)*SdfValue{
t44:=v266;_=t44;
t45:=v264;_=t45;
t46:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_172(t44,t45);_=t46;
if SdfTag(t46)=="ok"{return SdfScope(func(t47 *SdfFrame)*SdfValue{
v269:=SdfKeep(t47,SdfMove(SdfGet(t46,0)));_=v269;
t48:=v269;_=t48;
return t48;
});}
if SdfTag(t46)=="err"{return SdfScope(func(t49 *SdfFrame)*SdfValue{
v270:=SdfKeep(t49,SdfMove(SdfGet(t46,0)));_=v270;
t50:=v270;_=t50;
t51:=SdfPack("err", []*SdfValue{t50});_=t51;
SdfExit("return",0,t51);
return SdfUnit();
});}
return SdfFail();
}));_=t52;
return SdfConcatBytes(t42,t52);
}));_=t53;
v265=t53;
t54:=SdfBool(false);_=t54;
v268=t54;
return SdfUnit();
});
});
t55:=v265;_=t55;
t56:=SdfFromUnsigned(93,8);_=t56;
t57:=SdfBytes([]*SdfValue{t56});_=t57;
t58:=SdfConcatBytes(t55,t57);_=t58;
return t58;
});
}));_=t59;
return SdfConcatBytes(t21,t59);
}));_=t60;
t61:=SdfFromUnsigned(125,8);_=t61;
t62:=SdfBytes([]*SdfValue{t61});_=t62;
return SdfConcatBytes(t60,t62);
}));_=t63;
return SdfPack("ok", []*SdfValue{t63});
}));_=t64;
return t64;
}));
});
});}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212(v272 *SdfValue,v273 *SdfValue) *SdfValue { return sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212(sdfRecord12Unbox(v272),sdfSequence6Unbox(v273)) }
func sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212(g272 sdfRecord12,g273 []sdfRecord9) *SdfValue {
// checked non-owning Go native execution
t0:=g272;_=t0;
t1:=sdfRecord12Box(t0);_=t1;
t2:=g273;_=t2;
t3:=sdfSequence6Box(t2);_=t3;
t4:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_203(t1,t3);_=t4;
var t5 SdfNativeBytes;_=t5;
if SdfTag(t4)=="ok" {
g274:=SdfNativeBytesUnbox(SdfGet(t4,0));_=g274;
t6:=g274;_=t6;
t5=t6;
} else if SdfTag(t4)=="err" {
g275:=func()string{x:=SdfGet(t4,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g275;
t7:=g275;_=t7;
t8:=SdfTextChecked(t7);_=t8;
t9:=SdfPack("err",[]*SdfValue{t8});_=t9;
return t9;
} else { panic(SdfTrap{}) };
t10:=t5.Box();_=t10;
t11:=SdfPack("ok",[]*SdfValue{t10});_=t11;
return t11;
panic(SdfTrap{})
}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(v277 *SdfValue,v278 *SdfValue) *SdfValue { return sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(sdfRecord4Unbox(v277),sdfSequence6Unbox(v278)) }
func sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(g277 sdfRecord4,g278 []sdfRecord9) *SdfValue {
// checked non-owning Go native execution
t0:=g277;_=t0;
t1:=sdfRecord4Box(t0);_=t1;
t2:=g278;_=t2;
t3:=sdfSequence6Box(t2);_=t3;
t4:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_78(t1,t3);_=t4;
var t5 sdfRecord13;_=t5;
if SdfTag(t4)=="ok" {
g280:=sdfRecord13Unbox(SdfGet(t4,0));_=g280;
t6:=g280;_=t6;
t5=t6;
} else if SdfTag(t4)=="err" {
g281:=func()string{x:=SdfGet(t4,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g281;
t7:=g281;_=t7;
t8:=SdfTextChecked(t7);_=t8;
t9:=SdfPack("err",[]*SdfValue{t8});_=t9;
return t9;
} else { panic(SdfTrap{}) };
g279:=t5;_=g279;
t10:=uint8(32);_=t10;
t11:=uint8(32);_=t11;
t12:=uint8(45);_=t12;
t13:=uint8(45);_=t13;
t14:=uint8(62);_=t14;
t15:=uint8(32);_=t15;
t16:=SdfNativeBytesImport([]byte{t10,t11,t12,t13,t14,t15});_=t16;
t17:=g279;_=t17;
t18:=t17.F0;_=t18;
t19:=t18.F0;_=t19;
t20:=SdfTextChecked(t19);_=t20;
t21:=uint64(18446744073709551615);_=t21;
t22:=SdfFromUnsigned(uint64(t21),64);_=t22;
t23:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t20,t22);_=t23;
var t24 SdfNativeBytes;_=t24;
if SdfTag(t23)=="ok" {
g282:=SdfNativeBytesUnbox(SdfGet(t23,0));_=g282;
t25:=g282;_=t25;
t24=t25;
} else if SdfTag(t23)=="err" {
v283:=SdfGet(t23,0);_=v283;
t26:="invalid-text";_=t26;
t27:=SdfTextChecked(t26);_=t27;
t28:=SdfPack("err",[]*SdfValue{t27});_=t28;
return t28;
} else { panic(SdfTrap{}) };
t29:=SdfNativeBytesConcat(t16,t24);_=t29;
t30:=g279;_=t30;
t31:=t30.F0;_=t31;
t32:=t31.F3;_=t32;
t33:=sdfOption2Box(t32);_=t33;
var t34 SdfNativeBytes;_=t34;
if SdfTag(t33)=="some" {
g288:=sdfRecord3Unbox(SdfGet(t33,0));_=g288;
t35:=uint8(58);_=t35;
t36:=SdfNativeBytesImport([]byte{t35});_=t36;
t37:=g288;_=t37;
t38:=t37.F0;_=t38;
t39:=t38.F1;_=t39;
t40:=SdfFromUnsigned(uint64(t39),64);_=t40;
t41:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t40);_=t41;
var t42 SdfNativeBytes;_=t42;
if SdfTag(t41)=="ok" {
g289:=SdfNativeBytesUnbox(SdfGet(t41,0));_=g289;
t43:=g289;_=t43;
t42=t43;
} else if SdfTag(t41)=="err" {
g290:=func()string{x:=SdfGet(t41,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g290;
t44:=g290;_=t44;
t45:=SdfTextChecked(t44);_=t45;
t46:=SdfPack("err",[]*SdfValue{t45});_=t46;
return t46;
} else { panic(SdfTrap{}) };
t47:=SdfNativeBytesConcat(t36,t42);_=t47;
t48:=uint8(58);_=t48;
t49:=SdfNativeBytesImport([]byte{t48});_=t49;
t50:=SdfNativeBytesConcat(t47,t49);_=t50;
t51:=g288;_=t51;
t52:=t51.F0;_=t52;
t53:=t52.F2;_=t53;
t54:=SdfFromUnsigned(uint64(t53),64);_=t54;
t55:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t54);_=t55;
var t56 SdfNativeBytes;_=t56;
if SdfTag(t55)=="ok" {
g291:=SdfNativeBytesUnbox(SdfGet(t55,0));_=g291;
t57:=g291;_=t57;
t56=t57;
} else if SdfTag(t55)=="err" {
g292:=func()string{x:=SdfGet(t55,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g292;
t58:=g292;_=t58;
t59:=SdfTextChecked(t58);_=t59;
t60:=SdfPack("err",[]*SdfValue{t59});_=t60;
return t60;
} else { panic(SdfTrap{}) };
t61:=SdfNativeBytesConcat(t50,t56);_=t61;
t34=t61;
} else if SdfTag(t33)=="none" {
t62:=uint8(58);_=t62;
t63:=uint8(98);_=t63;
t64:=uint8(121);_=t64;
t65:=uint8(116);_=t65;
t66:=uint8(101);_=t66;
t67:=uint8(115);_=t67;
t68:=uint8(32);_=t68;
t69:=SdfNativeBytesImport([]byte{t62,t63,t64,t65,t66,t67,t68});_=t69;
t70:=g279;_=t70;
t71:=t70.F0;_=t71;
t72:=t71.F1;_=t72;
t73:=SdfFromUnsigned(uint64(t72),64);_=t73;
t74:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t73);_=t74;
var t75 SdfNativeBytes;_=t75;
if SdfTag(t74)=="ok" {
g284:=SdfNativeBytesUnbox(SdfGet(t74,0));_=g284;
t76:=g284;_=t76;
t75=t76;
} else if SdfTag(t74)=="err" {
g285:=func()string{x:=SdfGet(t74,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g285;
t77:=g285;_=t77;
t78:=SdfTextChecked(t77);_=t78;
t79:=SdfPack("err",[]*SdfValue{t78});_=t79;
return t79;
} else { panic(SdfTrap{}) };
t80:=SdfNativeBytesConcat(t69,t75);_=t80;
t81:=uint8(46);_=t81;
t82:=uint8(46);_=t82;
t83:=SdfNativeBytesImport([]byte{t81,t82});_=t83;
t84:=SdfNativeBytesConcat(t80,t83);_=t84;
t85:=g279;_=t85;
t86:=t85.F0;_=t86;
t87:=t86.F2;_=t87;
t88:=SdfFromUnsigned(uint64(t87),64);_=t88;
t89:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_58(t88);_=t89;
var t90 SdfNativeBytes;_=t90;
if SdfTag(t89)=="ok" {
g286:=SdfNativeBytesUnbox(SdfGet(t89,0));_=g286;
t91:=g286;_=t91;
t90=t91;
} else if SdfTag(t89)=="err" {
g287:=func()string{x:=SdfGet(t89,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g287;
t92:=g287;_=t92;
t93:=SdfTextChecked(t92);_=t93;
t94:=SdfPack("err",[]*SdfValue{t93});_=t94;
return t94;
} else { panic(SdfTrap{}) };
t95:=SdfNativeBytesConcat(t84,t90);_=t95;
t34=t95;
} else { panic(SdfTrap{}) };
t96:=SdfNativeBytesConcat(t29,t34);_=t96;
t97:=g279;_=t97;
t98:=t97.F1;_=t98;
t99:=sdfOption3Box(t98);_=t99;
var t100 SdfNativeBytes;_=t100;
if SdfTag(t99)=="some" {
g293:=sdfRecord4Unbox(SdfGet(t99,0));_=g293;
t101:=uint8(10);_=t101;
t102:=uint8(32);_=t102;
t103:=uint8(32);_=t103;
t104:=uint8(124);_=t104;
t105:=uint8(32);_=t105;
t106:=SdfNativeBytesImport([]byte{t101,t102,t103,t104,t105});_=t106;
t107:=g293;_=t107;
t108:=t107.F4;_=t108;
t109:=SdfNativeBytesConcat(t106,t108);_=t109;
t100=t109;
} else if SdfTag(t99)=="none" {
t110:=SdfNativeBytesImport([]byte{});_=t110;
t100=t110;
} else { panic(SdfTrap{}) };
t111:=SdfNativeBytesConcat(t96,t100);_=t111;
t112:=t111.Box();_=t112;
t113:=SdfPack("ok",[]*SdfValue{t112});_=t113;
return t113;
panic(SdfTrap{})
}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235(v295 *SdfValue,v296 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v295=SdfKeep(entry,v295);
v296=SdfKeep(entry,v296);
return SdfKeep(entry,SdfScope(func(t0 *SdfFrame)*SdfValue{
t332:=SdfKeep(t0,SdfScope(func(t1 *SdfFrame)*SdfValue{
t331:=SdfKeep(t1,SdfScope(func(t2 *SdfFrame)*SdfValue{
t204:=SdfKeep(t2,SdfScope(func(t3 *SdfFrame)*SdfValue{
t153:=SdfKeep(t3,SdfScope(func(t4 *SdfFrame)*SdfValue{
t84:=SdfKeep(t4,SdfScope(func(t5 *SdfFrame)*SdfValue{
t62:=SdfKeep(t5,SdfScope(func(t6 *SdfFrame)*SdfValue{
t49:=SdfKeep(t6,SdfScope(func(t7 *SdfFrame)*SdfValue{
t45:=SdfKeep(t7,SdfScope(func(t8 *SdfFrame)*SdfValue{
t19:=SdfKeep(t8,SdfScope(func(t9 *SdfFrame)*SdfValue{
t10:=v295;_=t10;
t11:=SdfGet(t10,0);_=t11;
t12:=SdfFromUnsigned(18446744073709551615,64);_=t12;
t13:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t11,t12);_=t13;
if SdfTag(t13)=="ok"{return SdfScope(func(t14 *SdfFrame)*SdfValue{
v297:=SdfKeep(t14,SdfMove(SdfGet(t13,0)));_=v297;
t15:=v297;_=t15;
return t15;
});}
if SdfTag(t13)=="err"{return SdfScope(func(t16 *SdfFrame)*SdfValue{
v298:=SdfKeep(t16,SdfMove(SdfGet(t13,0)));_=v298;
t17:=SdfText("invalid-text");_=t17;
t18:=SdfPack("err", []*SdfValue{t17});_=t18;
SdfExit("return",0,t18);
return SdfUnit();
});}
return SdfFail();
}));_=t19;
t44:=SdfKeep(t8,SdfScope(func(t20 *SdfFrame)*SdfValue{
t21:=v295;_=t21;
t22:=SdfGet(t21,1);_=t22;
if SdfTag(t22)=="some"{return SdfScope(func(t23 *SdfFrame)*SdfValue{
v299:=SdfKeep(t23,SdfMove(SdfGet(t22,0)));_=v299;
t41:=SdfKeep(t23,SdfScope(func(t24 *SdfFrame)*SdfValue{
t38:=SdfKeep(t24,SdfScope(func(t25 *SdfFrame)*SdfValue{
t26:=SdfFromUnsigned(91,8);_=t26;
t27:=SdfBytes([]*SdfValue{t26});_=t27;
t37:=SdfKeep(t25,SdfScope(func(t28 *SdfFrame)*SdfValue{
t29:=v299;_=t29;
t30:=SdfFromUnsigned(18446744073709551615,64);_=t30;
t31:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t29,t30);_=t31;
if SdfTag(t31)=="ok"{return SdfScope(func(t32 *SdfFrame)*SdfValue{
v300:=SdfKeep(t32,SdfMove(SdfGet(t31,0)));_=v300;
t33:=v300;_=t33;
return t33;
});}
if SdfTag(t31)=="err"{return SdfScope(func(t34 *SdfFrame)*SdfValue{
v301:=SdfKeep(t34,SdfMove(SdfGet(t31,0)));_=v301;
t35:=SdfText("invalid-text");_=t35;
t36:=SdfPack("err", []*SdfValue{t35});_=t36;
SdfExit("return",0,t36);
return SdfUnit();
});}
return SdfFail();
}));_=t37;
return SdfConcatBytes(t27,t37);
}));_=t38;
t39:=SdfFromUnsigned(93,8);_=t39;
t40:=SdfBytes([]*SdfValue{t39});_=t40;
return SdfConcatBytes(t38,t40);
}));_=t41;
return t41;
});}
if SdfTag(t22)=="none"{return SdfScope(func(t42 *SdfFrame)*SdfValue{
t43:=SdfBytes([]*SdfValue{});_=t43;
return t43;
});}
return SdfFail();
}));_=t44;
return SdfConcatBytes(t19,t44);
}));_=t45;
t46:=SdfFromUnsigned(58,8);_=t46;
t47:=SdfFromUnsigned(32,8);_=t47;
t48:=SdfBytes([]*SdfValue{t46,t47});_=t48;
return SdfConcatBytes(t45,t48);
}));_=t49;
t61:=SdfKeep(t6,SdfScope(func(t50 *SdfFrame)*SdfValue{
t51:=v295;_=t51;
t52:=SdfGet(t51,2);_=t52;
t53:=SdfGet(t52,0);_=t53;
t54:=SdfFromUnsigned(18446744073709551615,64);_=t54;
t55:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t53,t54);_=t55;
if SdfTag(t55)=="ok"{return SdfScope(func(t56 *SdfFrame)*SdfValue{
v302:=SdfKeep(t56,SdfMove(SdfGet(t55,0)));_=v302;
t57:=v302;_=t57;
return t57;
});}
if SdfTag(t55)=="err"{return SdfScope(func(t58 *SdfFrame)*SdfValue{
v303:=SdfKeep(t58,SdfMove(SdfGet(t55,0)));_=v303;
t59:=SdfText("invalid-text");_=t59;
t60:=SdfPack("err", []*SdfValue{t59});_=t60;
SdfExit("return",0,t60);
return SdfUnit();
});}
return SdfFail();
}));_=t61;
return SdfConcatBytes(t49,t61);
}));_=t62;
t83:=SdfKeep(t5,SdfScope(func(t63 *SdfFrame)*SdfValue{
t64:=v295;_=t64;
t65:=SdfGet(t64,3);_=t65;
if SdfTag(t65)=="some"{return SdfScope(func(t66 *SdfFrame)*SdfValue{
v304:=SdfKeep(t66,SdfMove(SdfGet(t65,0)));_=v304;
t80:=SdfKeep(t66,SdfScope(func(t67 *SdfFrame)*SdfValue{
t68:=SdfFromUnsigned(10,8);_=t68;
t69:=SdfBytes([]*SdfValue{t68});_=t69;
t79:=SdfKeep(t67,SdfScope(func(t70 *SdfFrame)*SdfValue{
t71:=v304;_=t71;
t72:=v296;_=t72;
t73:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(t71,t72);_=t73;
if SdfTag(t73)=="ok"{return SdfScope(func(t74 *SdfFrame)*SdfValue{
v305:=SdfKeep(t74,SdfMove(SdfGet(t73,0)));_=v305;
t75:=v305;_=t75;
return t75;
});}
if SdfTag(t73)=="err"{return SdfScope(func(t76 *SdfFrame)*SdfValue{
v306:=SdfKeep(t76,SdfMove(SdfGet(t73,0)));_=v306;
t77:=v306;_=t77;
t78:=SdfPack("err", []*SdfValue{t77});_=t78;
SdfExit("return",0,t78);
return SdfUnit();
});}
return SdfFail();
}));_=t79;
return SdfConcatBytes(t69,t79);
}));_=t80;
return t80;
});}
if SdfTag(t65)=="none"{return SdfScope(func(t81 *SdfFrame)*SdfValue{
t82:=SdfBytes([]*SdfValue{});_=t82;
return t82;
});}
return SdfFail();
}));_=t83;
return SdfConcatBytes(t62,t83);
}));_=t84;
t152:=SdfKeep(t4,SdfScope(func(t85 *SdfFrame)*SdfValue{
return SdfScope(func(t86 *SdfFrame)*SdfValue{
t87:=SdfBytes([]*SdfValue{});_=t87;
v307:=SdfKeep(t86,SdfMove(t87));_=v307;
t88:=SdfBool(true);_=t88;
v310:=SdfKeep(t86,SdfMove(t88));_=v310;
t89:=v295;_=t89;
t90:=SdfGet(t89,4);_=t90;
SdfEach(t90,309,func(t91 *SdfValue)*SdfValue{
return SdfScope(func(t92 *SdfFrame)*SdfValue{
v308:=SdfKeep(t92,SdfMove(t91));_=v308;
t147:=SdfKeep(t92,SdfScope(func(t93 *SdfFrame)*SdfValue{
t103:=SdfKeep(t93,SdfScope(func(t94 *SdfFrame)*SdfValue{
t95:=v307;_=t95;
t102:=SdfKeep(t94,SdfScope(func(t96 *SdfFrame)*SdfValue{
t97:=v310;_=t97;
if SdfTest(t97){return SdfScope(func(t98 *SdfFrame)*SdfValue{
t99:=SdfBytes([]*SdfValue{});_=t99;
return t99;
});}
return SdfScope(func(t100 *SdfFrame)*SdfValue{
t101:=SdfBytes([]*SdfValue{});_=t101;
return t101;
});
}));_=t102;
return SdfConcatBytes(t95,t102);
}));_=t103;
t146:=SdfKeep(t93,SdfScope(func(t104 *SdfFrame)*SdfValue{
t119:=SdfKeep(t104,SdfScope(func(t105 *SdfFrame)*SdfValue{
t106:=SdfFromUnsigned(10,8);_=t106;
t107:=SdfBytes([]*SdfValue{t106});_=t107;
t118:=SdfKeep(t105,SdfScope(func(t108 *SdfFrame)*SdfValue{
t109:=v308;_=t109;
t110:=SdfGet(t109,0);_=t110;
t111:=v296;_=t111;
t112:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(t110,t111);_=t112;
if SdfTag(t112)=="ok"{return SdfScope(func(t113 *SdfFrame)*SdfValue{
v311:=SdfKeep(t113,SdfMove(SdfGet(t112,0)));_=v311;
t114:=v311;_=t114;
return t114;
});}
if SdfTag(t112)=="err"{return SdfScope(func(t115 *SdfFrame)*SdfValue{
v312:=SdfKeep(t115,SdfMove(SdfGet(t112,0)));_=v312;
t116:=v312;_=t116;
t117:=SdfPack("err", []*SdfValue{t116});_=t117;
SdfExit("return",0,t117);
return SdfUnit();
});}
return SdfFail();
}));_=t118;
return SdfConcatBytes(t107,t118);
}));_=t119;
t145:=SdfKeep(t104,SdfScope(func(t120 *SdfFrame)*SdfValue{
t121:=v308;_=t121;
t122:=SdfGet(t121,1);_=t122;
if SdfTag(t122)=="some"{return SdfScope(func(t123 *SdfFrame)*SdfValue{
v313:=SdfKeep(t123,SdfMove(SdfGet(t122,0)));_=v313;
t142:=SdfKeep(t123,SdfScope(func(t124 *SdfFrame)*SdfValue{
t125:=SdfFromUnsigned(10,8);_=t125;
t126:=SdfFromUnsigned(32,8);_=t126;
t127:=SdfFromUnsigned(32,8);_=t127;
t128:=SdfFromUnsigned(61,8);_=t128;
t129:=SdfFromUnsigned(32,8);_=t129;
t130:=SdfBytes([]*SdfValue{t125,t126,t127,t128,t129});_=t130;
t141:=SdfKeep(t124,SdfScope(func(t131 *SdfFrame)*SdfValue{
t132:=v313;_=t132;
t133:=SdfGet(t132,0);_=t133;
t134:=SdfFromUnsigned(18446744073709551615,64);_=t134;
t135:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t133,t134);_=t135;
if SdfTag(t135)=="ok"{return SdfScope(func(t136 *SdfFrame)*SdfValue{
v314:=SdfKeep(t136,SdfMove(SdfGet(t135,0)));_=v314;
t137:=v314;_=t137;
return t137;
});}
if SdfTag(t135)=="err"{return SdfScope(func(t138 *SdfFrame)*SdfValue{
v315:=SdfKeep(t138,SdfMove(SdfGet(t135,0)));_=v315;
t139:=SdfText("invalid-text");_=t139;
t140:=SdfPack("err", []*SdfValue{t139});_=t140;
SdfExit("return",0,t140);
return SdfUnit();
});}
return SdfFail();
}));_=t141;
return SdfConcatBytes(t130,t141);
}));_=t142;
return t142;
});}
if SdfTag(t122)=="none"{return SdfScope(func(t143 *SdfFrame)*SdfValue{
t144:=SdfBytes([]*SdfValue{});_=t144;
return t144;
});}
return SdfFail();
}));_=t145;
return SdfConcatBytes(t119,t145);
}));_=t146;
return SdfConcatBytes(t103,t146);
}));_=t147;
v307=t147;
t148:=SdfBool(false);_=t148;
v310=t148;
return SdfUnit();
});
});
t149:=v307;_=t149;
t150:=SdfBytes([]*SdfValue{});_=t150;
t151:=SdfConcatBytes(t149,t150);_=t151;
return t151;
});
}));_=t152;
return SdfConcatBytes(t84,t152);
}));_=t153;
t203:=SdfKeep(t3,SdfScope(func(t154 *SdfFrame)*SdfValue{
return SdfScope(func(t155 *SdfFrame)*SdfValue{
t156:=SdfBytes([]*SdfValue{});_=t156;
v316:=SdfKeep(t155,SdfMove(t156));_=v316;
t157:=SdfBool(true);_=t157;
v319:=SdfKeep(t155,SdfMove(t157));_=v319;
t158:=v295;_=t158;
t159:=SdfGet(t158,5);_=t159;
SdfEach(t159,318,func(t160 *SdfValue)*SdfValue{
return SdfScope(func(t161 *SdfFrame)*SdfValue{
v317:=SdfKeep(t161,SdfMove(t160));_=v317;
t198:=SdfKeep(t161,SdfScope(func(t162 *SdfFrame)*SdfValue{
t172:=SdfKeep(t162,SdfScope(func(t163 *SdfFrame)*SdfValue{
t164:=v316;_=t164;
t171:=SdfKeep(t163,SdfScope(func(t165 *SdfFrame)*SdfValue{
t166:=v319;_=t166;
if SdfTest(t166){return SdfScope(func(t167 *SdfFrame)*SdfValue{
t168:=SdfBytes([]*SdfValue{});_=t168;
return t168;
});}
return SdfScope(func(t169 *SdfFrame)*SdfValue{
t170:=SdfBytes([]*SdfValue{});_=t170;
return t170;
});
}));_=t171;
return SdfConcatBytes(t164,t171);
}));_=t172;
t197:=SdfKeep(t162,SdfScope(func(t173 *SdfFrame)*SdfValue{
t174:=SdfFromUnsigned(10,8);_=t174;
t175:=SdfFromUnsigned(32,8);_=t175;
t176:=SdfFromUnsigned(32,8);_=t176;
t177:=SdfFromUnsigned(61,8);_=t177;
t178:=SdfFromUnsigned(32,8);_=t178;
t179:=SdfFromUnsigned(110,8);_=t179;
t180:=SdfFromUnsigned(111,8);_=t180;
t181:=SdfFromUnsigned(116,8);_=t181;
t182:=SdfFromUnsigned(101,8);_=t182;
t183:=SdfFromUnsigned(58,8);_=t183;
t184:=SdfFromUnsigned(32,8);_=t184;
t185:=SdfBytes([]*SdfValue{t174,t175,t176,t177,t178,t179,t180,t181,t182,t183,t184});_=t185;
t196:=SdfKeep(t173,SdfScope(func(t186 *SdfFrame)*SdfValue{
t187:=v317;_=t187;
t188:=SdfGet(t187,0);_=t188;
t189:=SdfFromUnsigned(18446744073709551615,64);_=t189;
t190:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t188,t189);_=t190;
if SdfTag(t190)=="ok"{return SdfScope(func(t191 *SdfFrame)*SdfValue{
v320:=SdfKeep(t191,SdfMove(SdfGet(t190,0)));_=v320;
t192:=v320;_=t192;
return t192;
});}
if SdfTag(t190)=="err"{return SdfScope(func(t193 *SdfFrame)*SdfValue{
v321:=SdfKeep(t193,SdfMove(SdfGet(t190,0)));_=v321;
t194:=SdfText("invalid-text");_=t194;
t195:=SdfPack("err", []*SdfValue{t194});_=t195;
SdfExit("return",0,t195);
return SdfUnit();
});}
return SdfFail();
}));_=t196;
return SdfConcatBytes(t185,t196);
}));_=t197;
return SdfConcatBytes(t172,t197);
}));_=t198;
v316=t198;
t199:=SdfBool(false);_=t199;
v319=t199;
return SdfUnit();
});
});
t200:=v316;_=t200;
t201:=SdfBytes([]*SdfValue{});_=t201;
t202:=SdfConcatBytes(t200,t201);_=t202;
return t202;
});
}));_=t203;
return SdfConcatBytes(t153,t203);
}));_=t204;
t330:=SdfKeep(t2,SdfScope(func(t205 *SdfFrame)*SdfValue{
return SdfScope(func(t206 *SdfFrame)*SdfValue{
t207:=SdfBytes([]*SdfValue{});_=t207;
v322:=SdfKeep(t206,SdfMove(t207));_=v322;
t208:=SdfBool(true);_=t208;
v325:=SdfKeep(t206,SdfMove(t208));_=v325;
t209:=v295;_=t209;
t210:=SdfGet(t209,6);_=t210;
SdfEach(t210,324,func(t211 *SdfValue)*SdfValue{
return SdfScope(func(t212 *SdfFrame)*SdfValue{
v323:=SdfKeep(t212,SdfMove(t211));_=v323;
t325:=SdfKeep(t212,SdfScope(func(t213 *SdfFrame)*SdfValue{
t223:=SdfKeep(t213,SdfScope(func(t214 *SdfFrame)*SdfValue{
t215:=v322;_=t215;
t222:=SdfKeep(t214,SdfScope(func(t216 *SdfFrame)*SdfValue{
t217:=v325;_=t217;
if SdfTest(t217){return SdfScope(func(t218 *SdfFrame)*SdfValue{
t219:=SdfBytes([]*SdfValue{});_=t219;
return t219;
});}
return SdfScope(func(t220 *SdfFrame)*SdfValue{
t221:=SdfBytes([]*SdfValue{});_=t221;
return t221;
});
}));_=t222;
return SdfConcatBytes(t215,t222);
}));_=t223;
t324:=SdfKeep(t213,SdfScope(func(t224 *SdfFrame)*SdfValue{
t250:=SdfKeep(t224,SdfScope(func(t225 *SdfFrame)*SdfValue{
t226:=SdfFromUnsigned(10,8);_=t226;
t227:=SdfFromUnsigned(32,8);_=t227;
t228:=SdfFromUnsigned(32,8);_=t228;
t229:=SdfFromUnsigned(61,8);_=t229;
t230:=SdfFromUnsigned(32,8);_=t230;
t231:=SdfFromUnsigned(104,8);_=t231;
t232:=SdfFromUnsigned(101,8);_=t232;
t233:=SdfFromUnsigned(108,8);_=t233;
t234:=SdfFromUnsigned(112,8);_=t234;
t235:=SdfFromUnsigned(58,8);_=t235;
t236:=SdfFromUnsigned(32,8);_=t236;
t237:=SdfBytes([]*SdfValue{t226,t227,t228,t229,t230,t231,t232,t233,t234,t235,t236});_=t237;
t249:=SdfKeep(t225,SdfScope(func(t238 *SdfFrame)*SdfValue{
t239:=v323;_=t239;
t240:=SdfGet(t239,0);_=t240;
t241:=SdfGet(t240,0);_=t241;
t242:=SdfFromUnsigned(18446744073709551615,64);_=t242;
t243:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_encode_5futf8(t241,t242);_=t243;
if SdfTag(t243)=="ok"{return SdfScope(func(t244 *SdfFrame)*SdfValue{
v326:=SdfKeep(t244,SdfMove(SdfGet(t243,0)));_=v326;
t245:=v326;_=t245;
return t245;
});}
if SdfTag(t243)=="err"{return SdfScope(func(t246 *SdfFrame)*SdfValue{
v327:=SdfKeep(t246,SdfMove(SdfGet(t243,0)));_=v327;
t247:=SdfText("invalid-text");_=t247;
t248:=SdfPack("err", []*SdfValue{t247});_=t248;
SdfExit("return",0,t248);
return SdfUnit();
});}
return SdfFail();
}));_=t249;
return SdfConcatBytes(t237,t249);
}));_=t250;
t323:=SdfKeep(t224,SdfScope(func(t251 *SdfFrame)*SdfValue{
return SdfScope(func(t252 *SdfFrame)*SdfValue{
t253:=SdfBytes([]*SdfValue{});_=t253;
v328:=SdfKeep(t252,SdfMove(t253));_=v328;
t254:=SdfBool(true);_=t254;
v331:=SdfKeep(t252,SdfMove(t254));_=v331;
t255:=v323;_=t255;
t256:=SdfGet(t255,1);_=t256;
SdfEach(t256,330,func(t257 *SdfValue)*SdfValue{
return SdfScope(func(t258 *SdfFrame)*SdfValue{
v329:=SdfKeep(t258,SdfMove(t257));_=v329;
t318:=SdfKeep(t258,SdfScope(func(t259 *SdfFrame)*SdfValue{
t269:=SdfKeep(t259,SdfScope(func(t260 *SdfFrame)*SdfValue{
t261:=v328;_=t261;
t268:=SdfKeep(t260,SdfScope(func(t262 *SdfFrame)*SdfValue{
t263:=v331;_=t263;
if SdfTest(t263){return SdfScope(func(t264 *SdfFrame)*SdfValue{
t265:=SdfBytes([]*SdfValue{});_=t265;
return t265;
});}
return SdfScope(func(t266 *SdfFrame)*SdfValue{
t267:=SdfBytes([]*SdfValue{});_=t267;
return t267;
});
}));_=t268;
return SdfConcatBytes(t261,t268);
}));_=t269;
t317:=SdfKeep(t259,SdfScope(func(t270 *SdfFrame)*SdfValue{
t306:=SdfKeep(t270,SdfScope(func(t271 *SdfFrame)*SdfValue{
t286:=SdfKeep(t271,SdfScope(func(t272 *SdfFrame)*SdfValue{
t273:=SdfFromUnsigned(10,8);_=t273;
t274:=SdfBytes([]*SdfValue{t273});_=t274;
t285:=SdfKeep(t272,SdfScope(func(t275 *SdfFrame)*SdfValue{
t276:=v329;_=t276;
t277:=SdfGet(t276,0);_=t277;
t278:=v296;_=t278;
t279:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_217(t277,t278);_=t279;
if SdfTag(t279)=="ok"{return SdfScope(func(t280 *SdfFrame)*SdfValue{
v332:=SdfKeep(t280,SdfMove(SdfGet(t279,0)));_=v332;
t281:=v332;_=t281;
return t281;
});}
if SdfTag(t279)=="err"{return SdfScope(func(t282 *SdfFrame)*SdfValue{
v333:=SdfKeep(t282,SdfMove(SdfGet(t279,0)));_=v333;
t283:=v333;_=t283;
t284:=SdfPack("err", []*SdfValue{t283});_=t284;
SdfExit("return",0,t284);
return SdfUnit();
});}
return SdfFail();
}));_=t285;
return SdfConcatBytes(t274,t285);
}));_=t286;
t287:=SdfFromUnsigned(10,8);_=t287;
t288:=SdfFromUnsigned(32,8);_=t288;
t289:=SdfFromUnsigned(32,8);_=t289;
t290:=SdfFromUnsigned(61,8);_=t290;
t291:=SdfFromUnsigned(32,8);_=t291;
t292:=SdfFromUnsigned(114,8);_=t292;
t293:=SdfFromUnsigned(101,8);_=t293;
t294:=SdfFromUnsigned(112,8);_=t294;
t295:=SdfFromUnsigned(108,8);_=t295;
t296:=SdfFromUnsigned(97,8);_=t296;
t297:=SdfFromUnsigned(99,8);_=t297;
t298:=SdfFromUnsigned(101,8);_=t298;
t299:=SdfFromUnsigned(109,8);_=t299;
t300:=SdfFromUnsigned(101,8);_=t300;
t301:=SdfFromUnsigned(110,8);_=t301;
t302:=SdfFromUnsigned(116,8);_=t302;
t303:=SdfFromUnsigned(58,8);_=t303;
t304:=SdfFromUnsigned(32,8);_=t304;
t305:=SdfBytes([]*SdfValue{t287,t288,t289,t290,t291,t292,t293,t294,t295,t296,t297,t298,t299,t300,t301,t302,t303,t304});_=t305;
return SdfConcatBytes(t286,t305);
}));_=t306;
t316:=SdfKeep(t270,SdfScope(func(t307 *SdfFrame)*SdfValue{
t308:=v329;_=t308;
t309:=SdfGet(t308,1);_=t309;
t310:=sdfFF1_60_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e02_63(t309);_=t310;
if SdfTag(t310)=="ok"{return SdfScope(func(t311 *SdfFrame)*SdfValue{
v334:=SdfKeep(t311,SdfMove(SdfGet(t310,0)));_=v334;
t312:=v334;_=t312;
return t312;
});}
if SdfTag(t310)=="err"{return SdfScope(func(t313 *SdfFrame)*SdfValue{
v335:=SdfKeep(t313,SdfMove(SdfGet(t310,0)));_=v335;
t314:=v335;_=t314;
t315:=SdfPack("err", []*SdfValue{t314});_=t315;
SdfExit("return",0,t315);
return SdfUnit();
});}
return SdfFail();
}));_=t316;
return SdfConcatBytes(t306,t316);
}));_=t317;
return SdfConcatBytes(t269,t317);
}));_=t318;
v328=t318;
t319:=SdfBool(false);_=t319;
v331=t319;
return SdfUnit();
});
});
t320:=v328;_=t320;
t321:=SdfBytes([]*SdfValue{});_=t321;
t322:=SdfConcatBytes(t320,t321);_=t322;
return t322;
});
}));_=t323;
return SdfConcatBytes(t250,t323);
}));_=t324;
return SdfConcatBytes(t223,t324);
}));_=t325;
v322=t325;
t326:=SdfBool(false);_=t326;
v325=t326;
return SdfUnit();
});
});
t327:=v322;_=t327;
t328:=SdfBytes([]*SdfValue{});_=t328;
t329:=SdfConcatBytes(t327,t328);_=t329;
return t329;
});
}));_=t330;
return SdfConcatBytes(t204,t330);
}));_=t331;
return SdfPack("ok", []*SdfValue{t331});
}));_=t332;
return t332;
}));
});
});}
func sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277(v337 *SdfValue,v338 *SdfValue)*SdfValue{return SdfFunction(func()*SdfValue{
return SdfScope(func(entry *SdfFrame)*SdfValue{
v337=SdfKeep(entry,v337);
v338=SdfKeep(entry,v338);
return SdfKeep(entry,SdfScope(func(t0 *SdfFrame)*SdfValue{
t38:=SdfKeep(t0,SdfScope(func(t1 *SdfFrame)*SdfValue{
t37:=SdfKeep(t1,SdfScope(func(t2 *SdfFrame)*SdfValue{
return SdfScope(func(t3 *SdfFrame)*SdfValue{
t4:=SdfBytes([]*SdfValue{});_=t4;
v339:=SdfKeep(t3,SdfMove(t4));_=v339;
t5:=SdfBool(true);_=t5;
v342:=SdfKeep(t3,SdfMove(t5));_=v342;
t6:=v337;_=t6;
t7:=SdfGet(t6,0);_=t7;
SdfEach(t7,341,func(t8 *SdfValue)*SdfValue{
return SdfScope(func(t9 *SdfFrame)*SdfValue{
v340:=SdfKeep(t9,SdfMove(t8));_=v340;
t32:=SdfKeep(t9,SdfScope(func(t10 *SdfFrame)*SdfValue{
t21:=SdfKeep(t10,SdfScope(func(t11 *SdfFrame)*SdfValue{
t12:=v339;_=t12;
t20:=SdfKeep(t11,SdfScope(func(t13 *SdfFrame)*SdfValue{
t14:=v342;_=t14;
if SdfTest(t14){return SdfScope(func(t15 *SdfFrame)*SdfValue{
t16:=SdfBytes([]*SdfValue{});_=t16;
return t16;
});}
return SdfScope(func(t17 *SdfFrame)*SdfValue{
t18:=SdfFromUnsigned(10,8);_=t18;
t19:=SdfBytes([]*SdfValue{t18});_=t19;
return t19;
});
}));_=t20;
return SdfConcatBytes(t12,t20);
}));_=t21;
t31:=SdfKeep(t10,SdfScope(func(t22 *SdfFrame)*SdfValue{
t23:=v340;_=t23;
t24:=v338;_=t24;
t25:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_235(t23,t24);_=t25;
if SdfTag(t25)=="ok"{return SdfScope(func(t26 *SdfFrame)*SdfValue{
v343:=SdfKeep(t26,SdfMove(SdfGet(t25,0)));_=v343;
t27:=v343;_=t27;
return t27;
});}
if SdfTag(t25)=="err"{return SdfScope(func(t28 *SdfFrame)*SdfValue{
v344:=SdfKeep(t28,SdfMove(SdfGet(t25,0)));_=v344;
t29:=v344;_=t29;
t30:=SdfPack("err", []*SdfValue{t29});_=t30;
SdfExit("return",0,t30);
return SdfUnit();
});}
return SdfFail();
}));_=t31;
return SdfConcatBytes(t21,t31);
}));_=t32;
v339=t32;
t33:=SdfBool(false);_=t33;
v342=t33;
return SdfUnit();
});
});
t34:=v339;_=t34;
t35:=SdfBytes([]*SdfValue{});_=t35;
t36:=SdfConcatBytes(t34,t35);_=t36;
return t36;
});
}));_=t37;
return SdfPack("ok", []*SdfValue{t37});
}));_=t38;
return t38;
}));
});
});}
func SdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman(v346 *SdfValue,v347 *SdfValue) *SdfValue { return sdfNativeSdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman(sdfRecord12Unbox(v346),sdfSequence6Unbox(v347)) }
func sdfNativeSdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman(g346 sdfRecord12,g347 []sdfRecord9) *SdfValue {
// checked non-owning Go native execution
t0:=g346;_=t0;
t1:=sdfRecord12Box(t0);_=t1;
t2:=g347;_=t2;
t3:=sdfSequence6Box(t2);_=t3;
t4:=sdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_277(t1,t3);_=t4;
var t5 SdfNativeBytes;_=t5;
if SdfTag(t4)=="ok" {
g348:=SdfNativeBytesUnbox(SdfGet(t4,0));_=g348;
t6:=g348;_=t6;
t5=t6;
} else if SdfTag(t4)=="err" {
g349:=func()string{x:=SdfGet(t4,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g349;
t7:=g349;_=t7;
t8:=SdfTextChecked(t7);_=t8;
t9:=SdfPack("err",[]*SdfValue{t8});_=t9;
return t9;
} else { panic(SdfTrap{}) };
t10:=t5.Box();_=t10;
t11:=uint64(18446744073709551615);_=t11;
t12:=SdfFromUnsigned(uint64(t11),64);_=t12;
t13:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t10,t12);_=t13;
var t14 string;_=t14;
if SdfTag(t13)=="ok" {
g350:=func()string{x:=SdfGet(t13,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g350;
t15:=g350;_=t15;
t14=t15;
} else if SdfTag(t13)=="err" {
v351:=SdfGet(t13,0);_=v351;
t16:="invalid-text";_=t16;
t17:=SdfTextChecked(t16);_=t17;
t18:=SdfPack("err",[]*SdfValue{t17});_=t18;
return t18;
} else { panic(SdfTrap{}) };
t19:=SdfTextChecked(t14);_=t19;
t20:=SdfPack("ok",[]*SdfValue{t19});_=t20;
return t20;
panic(SdfTrap{})
}
func SdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson(v353 *SdfValue,v354 *SdfValue) *SdfValue { return sdfNativeSdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson(sdfRecord12Unbox(v353),sdfSequence6Unbox(v354)) }
func sdfNativeSdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson(g353 sdfRecord12,g354 []sdfRecord9) *SdfValue {
// checked non-owning Go native execution
t0:=g353;_=t0;
t1:=g354;_=t1;
t2:=sdfNativesdfFF1_61_P3_39_library_3a13_3asdf_2ecore_2ddiag_3a0_3a9_0_2e1_2e03_212(t0,t1);_=t2;
var t3 SdfNativeBytes;_=t3;
if SdfTag(t2)=="ok" {
g355:=SdfNativeBytesUnbox(SdfGet(t2,0));_=g355;
t4:=g355;_=t4;
t3=t4;
} else if SdfTag(t2)=="err" {
g356:=func()string{x:=SdfGet(t2,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g356;
t5:=g356;_=t5;
t6:=SdfTextChecked(t5);_=t6;
t7:=SdfPack("err",[]*SdfValue{t6});_=t7;
return t7;
} else { panic(SdfTrap{}) };
t8:=t3.Box();_=t8;
t9:=uint64(18446744073709551615);_=t9;
t10:=SdfFromUnsigned(uint64(t9),64);_=t10;
t11:=SdfFF1_42_E3_17_sdf_2ebyte_5ftext1_113_decode_5futf8(t8,t10);_=t11;
var t12 string;_=t12;
if SdfTag(t11)=="ok" {
g357:=func()string{x:=SdfGet(t11,0);SdfCheckShape(x,"string",0,0,false);return SdfString(x)}();_=g357;
t13:=g357;_=t13;
t12=t13;
} else if SdfTag(t11)=="err" {
v358:=SdfGet(t11,0);_=v358;
t14:="invalid-text";_=t14;
t15:=SdfTextChecked(t14);_=t15;
t16:=SdfPack("err",[]*SdfValue{t15});_=t16;
return t16;
} else { panic(SdfTrap{}) };
t17:=SdfTextChecked(t12);_=t17;
t18:=SdfPack("ok",[]*SdfValue{t17});_=t18;
return t18;
panic(SdfTrap{})
}
func SdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(v360 *SdfValue) *SdfValue { return sdfNativeSdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(func()string{x:=v360;SdfCheckShape(x,"string",0,0,false);return SdfString(x)}()) }
func sdfNativeSdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(g360 string) *SdfValue {
// checked non-owning Go native execution
t0:=g360;_=t0;
fmt.Println(t0);
return SdfUnit();
panic(SdfTrap{})
}

func SdfProjectionTry[T any](body func()T)(value T,invalid bool){defer func(){if e:=recover();e!=nil{if _,ok:=e.(SdfTrap);!ok{panic(e)};invalid=true}}();return body(),false}
func SdfProjectionInt(v *SdfValue)*SdfProjectionBig.Int{return SdfInteger(v)}
var _=SdfProjectionFmt.Sprint
type MessageArg struct{Name string;Value string;}
type Message struct{Fallback string;Key SdfPresence[string];Arguments []MessageArg;}
type Label struct{Location SdfDepprovenance.Location;Message SdfPresence[Message];}
type TextEdit struct{Location SdfDepprovenance.Location;Replacement string;}
type SuggestedFix struct{Message Message;Edits []TextEdit;}
type Diagnostic struct{Severity string;Code SdfPresence[string];Message Message;Primary SdfPresence[SdfDepprovenance.Location];Labels []Label;Notes []Message;Fixes []SuggestedFix;}
type DiagnosticSet struct{Diagnostics []Diagnostic;}
type SourceSnapshot struct{Source string;Input []byte;}
func SdfTo0(v struct{},d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfUnit()}
func SdfFrom0(v *SdfValue,d uint64)struct{}{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"unit",0,0,false);return struct{}{}}
func SdfTo1(v string,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfTextChecked(v)}
func SdfFrom1(v *SdfValue,d uint64)string{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"string",0,0,false);return SdfString(v)}
func SdfTo2(v uint64,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfFromUnsigned(uint64(v),64)}
func SdfFrom2(v *SdfValue,d uint64)uint64{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"int",0,64,false);return uint64(SdfUnsigned(v))}
func SdfTo3(v SdfPresence[string],d uint64)*SdfValue{if d>128{panic(SdfTrap{})};if v.Present{return SdfPack("some",[]*SdfValue{SdfTo1(v.Value,d)})};return SdfPack("none",[]*SdfValue{})}
func SdfFrom3(v *SdfValue,d uint64)SdfPresence[string]{if d>128{panic(SdfTrap{})};if v==nil{panic(SdfTrap{})};switch SdfTag(v){case "some":SdfCheckShape(v,"some",1,0,false);case "none":SdfCheckShape(v,"none",0,0,false);default:panic(SdfTrap{})};if SdfTag(v)=="some"{return SdfPresence[string]{Present:true,Value:SdfFrom1(SdfGet(v,0),d)}};return SdfPresence[string]{}}
func SdfTo4(v SdfPresence[Message],d uint64)*SdfValue{if d>128{panic(SdfTrap{})};if v.Present{return SdfPack("some",[]*SdfValue{SdfTo16(v.Value,d)})};return SdfPack("none",[]*SdfValue{})}
func SdfFrom4(v *SdfValue,d uint64)SdfPresence[Message]{if d>128{panic(SdfTrap{})};if v==nil{panic(SdfTrap{})};switch SdfTag(v){case "some":SdfCheckShape(v,"some",1,0,false);case "none":SdfCheckShape(v,"none",0,0,false);default:panic(SdfTrap{})};if SdfTag(v)=="some"{return SdfPresence[Message]{Present:true,Value:SdfFrom16(SdfGet(v,0),d)}};return SdfPresence[Message]{}}
func SdfTo5(v SdfPresence[SdfDepprovenance.TextRange],d uint64)*SdfValue{if d>128{panic(SdfTrap{})};if v.Present{return SdfPack("some",[]*SdfValue{SdfTo24(v.Value,d)})};return SdfPack("none",[]*SdfValue{})}
func SdfFrom5(v *SdfValue,d uint64)SdfPresence[SdfDepprovenance.TextRange]{if d>128{panic(SdfTrap{})};if v==nil{panic(SdfTrap{})};switch SdfTag(v){case "some":SdfCheckShape(v,"some",1,0,false);case "none":SdfCheckShape(v,"none",0,0,false);default:panic(SdfTrap{})};if SdfTag(v)=="some"{return SdfPresence[SdfDepprovenance.TextRange]{Present:true,Value:SdfFrom24(SdfGet(v,0),d)}};return SdfPresence[SdfDepprovenance.TextRange]{}}
func SdfTo6(v SdfPresence[SdfDepprovenance.Location],d uint64)*SdfValue{if d>128{panic(SdfTrap{})};if v.Present{return SdfPack("some",[]*SdfValue{SdfTo25(v.Value,d)})};return SdfPack("none",[]*SdfValue{})}
func SdfFrom6(v *SdfValue,d uint64)SdfPresence[SdfDepprovenance.Location]{if d>128{panic(SdfTrap{})};if v==nil{panic(SdfTrap{})};switch SdfTag(v){case "some":SdfCheckShape(v,"some",1,0,false);case "none":SdfCheckShape(v,"none",0,0,false);default:panic(SdfTrap{})};if SdfTag(v)=="some"{return SdfPresence[SdfDepprovenance.Location]{Present:true,Value:SdfFrom25(SdfGet(v,0),d)}};return SdfPresence[SdfDepprovenance.Location]{}}
func SdfTo7(v []MessageArg,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};values:=make([]*SdfValue,len(v));for i,x:=range v{values[i]=SdfTo15(x,d)};return SdfPack("sequence",values)}
func SdfFrom7(v *SdfValue,d uint64)[]MessageArg{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"sequence",-1,0,false);values:=make([]MessageArg,int(SdfSequenceLength(v)));for i:=range values{values[i]=SdfFrom15(SdfGet(v,i),d)};return values}
func SdfTo8(v []Message,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};values:=make([]*SdfValue,len(v));for i,x:=range v{values[i]=SdfTo16(x,d)};return SdfPack("sequence",values)}
func SdfFrom8(v *SdfValue,d uint64)[]Message{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"sequence",-1,0,false);values:=make([]Message,int(SdfSequenceLength(v)));for i:=range values{values[i]=SdfFrom16(SdfGet(v,i),d)};return values}
func SdfTo9(v []Label,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};values:=make([]*SdfValue,len(v));for i,x:=range v{values[i]=SdfTo17(x,d)};return SdfPack("sequence",values)}
func SdfFrom9(v *SdfValue,d uint64)[]Label{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"sequence",-1,0,false);values:=make([]Label,int(SdfSequenceLength(v)));for i:=range values{values[i]=SdfFrom17(SdfGet(v,i),d)};return values}
func SdfTo10(v []TextEdit,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};values:=make([]*SdfValue,len(v));for i,x:=range v{values[i]=SdfTo18(x,d)};return SdfPack("sequence",values)}
func SdfFrom10(v *SdfValue,d uint64)[]TextEdit{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"sequence",-1,0,false);values:=make([]TextEdit,int(SdfSequenceLength(v)));for i:=range values{values[i]=SdfFrom18(SdfGet(v,i),d)};return values}
func SdfTo11(v []SuggestedFix,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};values:=make([]*SdfValue,len(v));for i,x:=range v{values[i]=SdfTo19(x,d)};return SdfPack("sequence",values)}
func SdfFrom11(v *SdfValue,d uint64)[]SuggestedFix{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"sequence",-1,0,false);values:=make([]SuggestedFix,int(SdfSequenceLength(v)));for i:=range values{values[i]=SdfFrom19(SdfGet(v,i),d)};return values}
func SdfTo12(v []Diagnostic,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};values:=make([]*SdfValue,len(v));for i,x:=range v{values[i]=SdfTo20(x,d)};return SdfPack("sequence",values)}
func SdfFrom12(v *SdfValue,d uint64)[]Diagnostic{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"sequence",-1,0,false);values:=make([]Diagnostic,int(SdfSequenceLength(v)));for i:=range values{values[i]=SdfFrom20(SdfGet(v,i),d)};return values}
func SdfTo13(v []SourceSnapshot,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};values:=make([]*SdfValue,len(v));for i,x:=range v{values[i]=SdfTo22(x,d)};return SdfPack("sequence",values)}
func SdfFrom13(v *SdfValue,d uint64)[]SourceSnapshot{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"sequence",-1,0,false);values:=make([]SourceSnapshot,int(SdfSequenceLength(v)));for i:=range values{values[i]=SdfFrom22(SdfGet(v,i),d)};return values}
func SdfTo14(v SdfResult[string,string],d uint64)*SdfValue{if d>128{panic(SdfTrap{})};if v.IsOk{return SdfPack("ok",[]*SdfValue{SdfTo1(v.Value,d)})};return SdfPack("err",[]*SdfValue{SdfTo1(v.Error,d)})}
func SdfFrom14(v *SdfValue,d uint64)SdfResult[string,string]{if d>128{panic(SdfTrap{})};if v==nil{panic(SdfTrap{})};switch SdfTag(v){case "ok":SdfCheckShape(v,"ok",1,0,false);case "err":SdfCheckShape(v,"err",1,0,false);default:panic(SdfTrap{})};if SdfTag(v)=="ok"{return SdfResult[string,string]{IsOk:true,Value:SdfFrom1(SdfGet(v,0),d)}};return SdfResult[string,string]{Error:SdfFrom1(SdfGet(v,0),d)}}
func SdfTo15(v MessageArg,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",[]*SdfValue{SdfTo1(v.Name,d),SdfTo1(v.Value,d)})}
func SdfFrom15(v *SdfValue,d uint64)MessageArg{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_MessageArg",2,0,false);return MessageArg{Name:SdfFrom1(SdfGet(v,0),d),Value:SdfFrom1(SdfGet(v,1),d),}}
func SdfTo16(v Message,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message",[]*SdfValue{SdfTo1(v.Fallback,d),SdfTo3(v.Key,d),SdfTo7(v.Arguments,d)})}
func SdfFrom16(v *SdfValue,d uint64)Message{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_43_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e07_Message",3,0,false);return Message{Fallback:SdfFrom1(SdfGet(v,0),d),Key:SdfFrom3(SdfGet(v,1),d),Arguments:SdfFrom7(SdfGet(v,2),d),}}
func SdfTo17(v Label,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label",[]*SdfValue{SdfTo25(v.Location,d),SdfTo4(v.Message,d)})}
func SdfFrom17(v *SdfValue,d uint64)Label{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_41_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e05_Label",2,0,false);return Label{Location:SdfFrom25(SdfGet(v,0),d),Message:SdfFrom4(SdfGet(v,1),d),}}
func SdfTo18(v TextEdit,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit",[]*SdfValue{SdfTo25(v.Location,d),SdfTo1(v.Replacement,d)})}
func SdfFrom18(v *SdfValue,d uint64)TextEdit{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_44_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e08_TextEdit",2,0,false);return TextEdit{Location:SdfFrom25(SdfGet(v,0),d),Replacement:SdfFrom1(SdfGet(v,1),d),}}
func SdfTo19(v SuggestedFix,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix",[]*SdfValue{SdfTo16(v.Message,d),SdfTo10(v.Edits,d)})}
func SdfFrom19(v *SdfValue,d uint64)SuggestedFix{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_SuggestedFix",2,0,false);return SuggestedFix{Message:SdfFrom16(SdfGet(v,0),d),Edits:SdfFrom10(SdfGet(v,1),d),}}
func SdfTo20(v Diagnostic,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic",[]*SdfValue{SdfTo1(v.Severity,d),SdfTo3(v.Code,d),SdfTo16(v.Message,d),SdfTo6(v.Primary,d),SdfTo9(v.Labels,d),SdfTo8(v.Notes,d),SdfTo11(v.Fixes,d)})}
func SdfFrom20(v *SdfValue,d uint64)Diagnostic{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_47_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e010_Diagnostic",7,0,false);return Diagnostic{Severity:SdfFrom1(SdfGet(v,0),d),Code:SdfFrom3(SdfGet(v,1),d),Message:SdfFrom16(SdfGet(v,2),d),Primary:SdfFrom6(SdfGet(v,3),d),Labels:SdfFrom9(SdfGet(v,4),d),Notes:SdfFrom8(SdfGet(v,5),d),Fixes:SdfFrom11(SdfGet(v,6),d),}}
func SdfTo21(v DiagnosticSet,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet",[]*SdfValue{SdfTo12(v.Diagnostics,d)})}
func SdfFrom21(v *SdfValue,d uint64)DiagnosticSet{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_DiagnosticSet",1,0,false);return DiagnosticSet{Diagnostics:SdfFrom12(SdfGet(v,0),d),}}
func SdfTo22(v SourceSnapshot,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",[]*SdfValue{SdfTo1(v.Source,d),SdfTo26(v.Input,d)})}
func SdfFrom22(v *SdfValue,d uint64)SourceSnapshot{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_SourceSnapshot",2,0,false);return SourceSnapshot{Source:SdfFrom1(SdfGet(v,0),d),Input:SdfFrom26(SdfGet(v,1),d),}}
func SdfTo23(v SdfDepprovenance.Position,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",[]*SdfValue{SdfTo2(v.Offset,d),SdfTo2(v.Line,d),SdfTo2(v.Column,d)})}
func SdfFrom23(v *SdfValue,d uint64)SdfDepprovenance.Position{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Position",3,0,false);return SdfDepprovenance.Position{Offset:SdfFrom2(SdfGet(v,0),d),Line:SdfFrom2(SdfGet(v,1),d),Column:SdfFrom2(SdfGet(v,2),d),}}
func SdfTo24(v SdfDepprovenance.TextRange,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",[]*SdfValue{SdfTo23(v.Start,d),SdfTo23(v.End,d)})}
func SdfFrom24(v *SdfValue,d uint64)SdfDepprovenance.TextRange{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_44_E3_16_sdf_2eprovenance9_0_2e2_2e09_TextRange",2,0,false);return SdfDepprovenance.TextRange{Start:SdfFrom23(SdfGet(v,0),d),End:SdfFrom23(SdfGet(v,1),d),}}
func SdfTo25(v SdfDepprovenance.Location,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfPack("SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location",[]*SdfValue{SdfTo1(v.Source,d),SdfTo2(v.Start,d),SdfTo2(v.End,d),SdfTo5(v.Text,d),SdfTo26(v.Bytes,d)})}
func SdfFrom25(v *SdfValue,d uint64)SdfDepprovenance.Location{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"SdfTN1_43_E3_16_sdf_2eprovenance9_0_2e2_2e08_Location",5,0,false);return SdfDepprovenance.Location{Source:SdfFrom1(SdfGet(v,0),d),Start:SdfFrom2(SdfGet(v,1),d),End:SdfFrom2(SdfGet(v,2),d),Text:SdfFrom5(SdfGet(v,3),d),Bytes:SdfFrom26(SdfGet(v,4),d),}}
func SdfTo26(v []byte,d uint64)*SdfValue{if d>128{panic(SdfTrap{})};return SdfImportBytes(v)}
func SdfFrom26(v *SdfValue,d uint64)[]byte{if d>128{panic(SdfTrap{})};SdfCheckShape(v,"bytes",0,0,false);return SdfExportBytes(v)}
func SdfNativeTo1(v string,d uint64)string{if d>128{panic(SdfTrap{})};return SdfNativeString(v)}
func SdfNativeFrom1(v string,d uint64)string{if d>128{panic(SdfTrap{})};return SdfNativeString(v)}
func SdfNativeTo2(v uint64,d uint64)uint64{if d>128{panic(SdfTrap{})};return v}
func SdfNativeFrom2(v uint64,d uint64)uint64{if d>128{panic(SdfTrap{})};return v}
func SdfNativeTo3(v SdfPresence[string],d uint64)SdfPresence[string]{if d>128{panic(SdfTrap{})};if v.Present{return SdfPresence[string]{Present:true,Value:SdfNativeTo1(v.Value,d)}};return SdfPresence[string]{}}
func SdfNativeFrom3(v SdfPresence[string],d uint64)SdfPresence[string]{if d>128{panic(SdfTrap{})};if v.Present{return SdfPresence[string]{Present:true,Value:SdfNativeFrom1(v.Value,d)}};return SdfPresence[string]{}}
func SdfNativeTo4(v SdfPresence[Message],d uint64)SdfPresence[sdfRecord1]{if d>128{panic(SdfTrap{})};if v.Present{return SdfPresence[sdfRecord1]{Present:true,Value:SdfNativeTo16(v.Value,d)}};return SdfPresence[sdfRecord1]{}}
func SdfNativeFrom4(v SdfPresence[sdfRecord1],d uint64)SdfPresence[Message]{if d>128{panic(SdfTrap{})};if v.Present{return SdfPresence[Message]{Present:true,Value:SdfNativeFrom16(v.Value,d)}};return SdfPresence[Message]{}}
func SdfNativeTo5(v SdfPresence[SdfDepprovenance.TextRange],d uint64)SdfPresence[sdfRecord3]{if d>128{panic(SdfTrap{})};if v.Present{return SdfPresence[sdfRecord3]{Present:true,Value:SdfNativeTo24(v.Value,d)}};return SdfPresence[sdfRecord3]{}}
func SdfNativeFrom5(v SdfPresence[sdfRecord3],d uint64)SdfPresence[SdfDepprovenance.TextRange]{if d>128{panic(SdfTrap{})};if v.Present{return SdfPresence[SdfDepprovenance.TextRange]{Present:true,Value:SdfNativeFrom24(v.Value,d)}};return SdfPresence[SdfDepprovenance.TextRange]{}}
func SdfNativeTo6(v SdfPresence[SdfDepprovenance.Location],d uint64)SdfPresence[sdfRecord4]{if d>128{panic(SdfTrap{})};if v.Present{return SdfPresence[sdfRecord4]{Present:true,Value:SdfNativeTo25(v.Value,d)}};return SdfPresence[sdfRecord4]{}}
func SdfNativeFrom6(v SdfPresence[sdfRecord4],d uint64)SdfPresence[SdfDepprovenance.Location]{if d>128{panic(SdfTrap{})};if v.Present{return SdfPresence[SdfDepprovenance.Location]{Present:true,Value:SdfNativeFrom25(v.Value,d)}};return SdfPresence[SdfDepprovenance.Location]{}}
func SdfNativeTo7(v []MessageArg,d uint64)[]sdfRecord0{if d>128{panic(SdfTrap{})};a:=make([]sdfRecord0,len(v));for i,x:=range v{a[i]=SdfNativeTo15(x,d)};return a}
func SdfNativeFrom7(v []sdfRecord0,d uint64)[]MessageArg{if d>128{panic(SdfTrap{})};a:=make([]MessageArg,len(v));for i,x:=range v{a[i]=SdfNativeFrom15(x,d)};return a}
func SdfNativeTo8(v []Message,d uint64)[]sdfRecord1{if d>128{panic(SdfTrap{})};a:=make([]sdfRecord1,len(v));for i,x:=range v{a[i]=SdfNativeTo16(x,d)};return a}
func SdfNativeFrom8(v []sdfRecord1,d uint64)[]Message{if d>128{panic(SdfTrap{})};a:=make([]Message,len(v));for i,x:=range v{a[i]=SdfNativeFrom16(x,d)};return a}
func SdfNativeTo9(v []Label,d uint64)[]sdfRecord5{if d>128{panic(SdfTrap{})};a:=make([]sdfRecord5,len(v));for i,x:=range v{a[i]=SdfNativeTo17(x,d)};return a}
func SdfNativeFrom9(v []sdfRecord5,d uint64)[]Label{if d>128{panic(SdfTrap{})};a:=make([]Label,len(v));for i,x:=range v{a[i]=SdfNativeFrom17(x,d)};return a}
func SdfNativeTo10(v []TextEdit,d uint64)[]sdfRecord6{if d>128{panic(SdfTrap{})};a:=make([]sdfRecord6,len(v));for i,x:=range v{a[i]=SdfNativeTo18(x,d)};return a}
func SdfNativeFrom10(v []sdfRecord6,d uint64)[]TextEdit{if d>128{panic(SdfTrap{})};a:=make([]TextEdit,len(v));for i,x:=range v{a[i]=SdfNativeFrom18(x,d)};return a}
func SdfNativeTo11(v []SuggestedFix,d uint64)[]sdfRecord7{if d>128{panic(SdfTrap{})};a:=make([]sdfRecord7,len(v));for i,x:=range v{a[i]=SdfNativeTo19(x,d)};return a}
func SdfNativeFrom11(v []sdfRecord7,d uint64)[]SuggestedFix{if d>128{panic(SdfTrap{})};a:=make([]SuggestedFix,len(v));for i,x:=range v{a[i]=SdfNativeFrom19(x,d)};return a}
func SdfNativeTo12(v []Diagnostic,d uint64)[]sdfRecord8{if d>128{panic(SdfTrap{})};a:=make([]sdfRecord8,len(v));for i,x:=range v{a[i]=SdfNativeTo20(x,d)};return a}
func SdfNativeFrom12(v []sdfRecord8,d uint64)[]Diagnostic{if d>128{panic(SdfTrap{})};a:=make([]Diagnostic,len(v));for i,x:=range v{a[i]=SdfNativeFrom20(x,d)};return a}
func SdfNativeTo13(v []SourceSnapshot,d uint64)[]sdfRecord9{if d>128{panic(SdfTrap{})};a:=make([]sdfRecord9,len(v));for i,x:=range v{a[i]=SdfNativeTo22(x,d)};return a}
func SdfNativeFrom13(v []sdfRecord9,d uint64)[]SourceSnapshot{if d>128{panic(SdfTrap{})};a:=make([]SourceSnapshot,len(v));for i,x:=range v{a[i]=SdfNativeFrom22(x,d)};return a}
func SdfNativeTo15(v MessageArg,d uint64)sdfRecord0{if d>128{panic(SdfTrap{})};return sdfRecord0{F0:SdfNativeTo1(v.Name,d),F1:SdfNativeTo1(v.Value,d),}}
func SdfNativeFrom15(v sdfRecord0,d uint64)MessageArg{if d>128{panic(SdfTrap{})};return MessageArg{Name:SdfNativeFrom1(v.F0,d),Value:SdfNativeFrom1(v.F1,d),}}
func SdfNativeTo16(v Message,d uint64)sdfRecord1{if d>128{panic(SdfTrap{})};return sdfRecord1{F0:SdfNativeTo1(v.Fallback,d),F1:SdfNativeTo3(v.Key,d),F2:SdfNativeTo7(v.Arguments,d),}}
func SdfNativeFrom16(v sdfRecord1,d uint64)Message{if d>128{panic(SdfTrap{})};return Message{Fallback:SdfNativeFrom1(v.F0,d),Key:SdfNativeFrom3(v.F1,d),Arguments:SdfNativeFrom7(v.F2,d),}}
func SdfNativeTo17(v Label,d uint64)sdfRecord5{if d>128{panic(SdfTrap{})};return sdfRecord5{F0:SdfNativeTo25(v.Location,d),F1:SdfNativeTo4(v.Message,d),}}
func SdfNativeFrom17(v sdfRecord5,d uint64)Label{if d>128{panic(SdfTrap{})};return Label{Location:SdfNativeFrom25(v.F0,d),Message:SdfNativeFrom4(v.F1,d),}}
func SdfNativeTo18(v TextEdit,d uint64)sdfRecord6{if d>128{panic(SdfTrap{})};return sdfRecord6{F0:SdfNativeTo25(v.Location,d),F1:SdfNativeTo1(v.Replacement,d),}}
func SdfNativeFrom18(v sdfRecord6,d uint64)TextEdit{if d>128{panic(SdfTrap{})};return TextEdit{Location:SdfNativeFrom25(v.F0,d),Replacement:SdfNativeFrom1(v.F1,d),}}
func SdfNativeTo19(v SuggestedFix,d uint64)sdfRecord7{if d>128{panic(SdfTrap{})};return sdfRecord7{F0:SdfNativeTo16(v.Message,d),F1:SdfNativeTo10(v.Edits,d),}}
func SdfNativeFrom19(v sdfRecord7,d uint64)SuggestedFix{if d>128{panic(SdfTrap{})};return SuggestedFix{Message:SdfNativeFrom16(v.F0,d),Edits:SdfNativeFrom10(v.F1,d),}}
func SdfNativeTo20(v Diagnostic,d uint64)sdfRecord8{if d>128{panic(SdfTrap{})};return sdfRecord8{F0:SdfNativeTo1(v.Severity,d),F1:SdfNativeTo3(v.Code,d),F2:SdfNativeTo16(v.Message,d),F3:SdfNativeTo6(v.Primary,d),F4:SdfNativeTo9(v.Labels,d),F5:SdfNativeTo8(v.Notes,d),F6:SdfNativeTo11(v.Fixes,d),}}
func SdfNativeFrom20(v sdfRecord8,d uint64)Diagnostic{if d>128{panic(SdfTrap{})};return Diagnostic{Severity:SdfNativeFrom1(v.F0,d),Code:SdfNativeFrom3(v.F1,d),Message:SdfNativeFrom16(v.F2,d),Primary:SdfNativeFrom6(v.F3,d),Labels:SdfNativeFrom9(v.F4,d),Notes:SdfNativeFrom8(v.F5,d),Fixes:SdfNativeFrom11(v.F6,d),}}
func SdfNativeTo21(v DiagnosticSet,d uint64)sdfRecord12{if d>128{panic(SdfTrap{})};return sdfRecord12{F0:SdfNativeTo12(v.Diagnostics,d),}}
func SdfNativeFrom21(v sdfRecord12,d uint64)DiagnosticSet{if d>128{panic(SdfTrap{})};return DiagnosticSet{Diagnostics:SdfNativeFrom12(v.F0,d),}}
func SdfNativeTo22(v SourceSnapshot,d uint64)sdfRecord9{if d>128{panic(SdfTrap{})};return sdfRecord9{F0:SdfNativeTo1(v.Source,d),F1:SdfNativeTo26(v.Input,d),}}
func SdfNativeFrom22(v sdfRecord9,d uint64)SourceSnapshot{if d>128{panic(SdfTrap{})};return SourceSnapshot{Source:SdfNativeFrom1(v.F0,d),Input:SdfNativeFrom26(v.F1,d),}}
func SdfNativeTo23(v SdfDepprovenance.Position,d uint64)sdfRecord2{if d>128{panic(SdfTrap{})};return sdfRecord2{F0:SdfNativeTo2(v.Offset,d),F1:SdfNativeTo2(v.Line,d),F2:SdfNativeTo2(v.Column,d),}}
func SdfNativeFrom23(v sdfRecord2,d uint64)SdfDepprovenance.Position{if d>128{panic(SdfTrap{})};return SdfDepprovenance.Position{Offset:SdfNativeFrom2(v.F0,d),Line:SdfNativeFrom2(v.F1,d),Column:SdfNativeFrom2(v.F2,d),}}
func SdfNativeTo24(v SdfDepprovenance.TextRange,d uint64)sdfRecord3{if d>128{panic(SdfTrap{})};return sdfRecord3{F0:SdfNativeTo23(v.Start,d),F1:SdfNativeTo23(v.End,d),}}
func SdfNativeFrom24(v sdfRecord3,d uint64)SdfDepprovenance.TextRange{if d>128{panic(SdfTrap{})};return SdfDepprovenance.TextRange{Start:SdfNativeFrom23(v.F0,d),End:SdfNativeFrom23(v.F1,d),}}
func SdfNativeTo25(v SdfDepprovenance.Location,d uint64)sdfRecord4{if d>128{panic(SdfTrap{})};return sdfRecord4{F0:SdfNativeTo1(v.Source,d),F1:SdfNativeTo2(v.Start,d),F2:SdfNativeTo2(v.End,d),F3:SdfNativeTo5(v.Text,d),F4:SdfNativeTo26(v.Bytes,d),}}
func SdfNativeFrom25(v sdfRecord4,d uint64)SdfDepprovenance.Location{if d>128{panic(SdfTrap{})};return SdfDepprovenance.Location{Source:SdfNativeFrom1(v.F0,d),Start:SdfNativeFrom2(v.F1,d),End:SdfNativeFrom2(v.F2,d),Text:SdfNativeFrom5(v.F3,d),Bytes:SdfNativeFrom26(v.F4,d),}}
func SdfNativeTo26(v []byte,d uint64)SdfNativeBytes{if d>128{panic(SdfTrap{})};return SdfNativeBytesImport(v)}
func SdfNativeFrom26(v SdfNativeBytes,d uint64)[]byte{if d>128{panic(SdfTrap{})};return v.Export()}
func MakeDiagnostic(severity string,code SdfPresence[string],message Message,primary SdfPresence[SdfDepprovenance.Location],labels []Label,notes []Message,fixes []SuggestedFix)Diagnostic{SdfArg0:=func()string{return SdfNativeTo1(severity,0)}();SdfArg1:=func()SdfPresence[string]{return SdfNativeTo3(code,0)}();SdfArg2:=func()sdfRecord1{return SdfNativeTo16(message,0)}();SdfArg3:=func()SdfPresence[sdfRecord4]{return SdfNativeTo6(primary,0)}();SdfArg4:=func()[]sdfRecord5{return SdfNativeTo9(labels,0)}();SdfArg5:=func()[]sdfRecord1{return SdfNativeTo8(notes,0)}();SdfArg6:=func()[]sdfRecord7{return SdfNativeTo11(fixes,0)}();SdfResultValue:=sdfNativeSdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fDiagnostic(SdfArg0,SdfArg1,SdfArg2,SdfArg3,SdfArg4,SdfArg5,SdfArg6);return SdfNativeFrom20(SdfResultValue,0)}
func MakeDiagnosticSet(diagnostics []Diagnostic)DiagnosticSet{SdfArg0:=func()[]sdfRecord8{return SdfNativeTo12(diagnostics,0)}();SdfResultValue:=sdfNativeSdfFF1_57_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e020_make_5fDiagnosticSet(SdfArg0);return SdfNativeFrom21(SdfResultValue,0)}
func MakeLabel(location SdfDepprovenance.Location,message SdfPresence[Message])Label{SdfArg0:=func()sdfRecord4{return SdfNativeTo25(location,0)}();SdfArg1:=func()SdfPresence[sdfRecord1]{return SdfNativeTo4(message,0)}();SdfResultValue:=sdfNativeSdfFF1_49_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e012_make_5fLabel(SdfArg0,SdfArg1);return SdfNativeFrom17(SdfResultValue,0)}
func MakeMessage(fallback string,key SdfPresence[string],arguments []MessageArg)Message{SdfArg0:=func()string{return SdfNativeTo1(fallback,0)}();SdfArg1:=func()SdfPresence[string]{return SdfNativeTo3(key,0)}();SdfArg2:=func()[]sdfRecord0{return SdfNativeTo7(arguments,0)}();SdfResultValue:=sdfNativeSdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_make_5fMessage(SdfArg0,SdfArg1,SdfArg2);return SdfNativeFrom16(SdfResultValue,0)}
func MakeMessageArg(name string,value string)MessageArg{SdfArg0:=func()string{return SdfNativeTo1(name,0)}();SdfArg1:=func()string{return SdfNativeTo1(value,0)}();SdfResultValue:=sdfNativeSdfFF1_54_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e017_make_5fMessageArg(SdfArg0,SdfArg1);return SdfNativeFrom15(SdfResultValue,0)}
func MakeSourceSnapshot(source string,input []byte)SourceSnapshot{SdfArg0:=func()string{return SdfNativeTo1(source,0)}();SdfArg1:=func()SdfNativeBytes{return SdfNativeTo26(input,0)}();SdfResultValue:=sdfNativeSdfFF1_58_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e021_make_5fSourceSnapshot(SdfArg0,SdfArg1);return SdfNativeFrom22(SdfResultValue,0)}
func MakeSuggestedFix(message Message,edits []TextEdit)SuggestedFix{SdfArg0:=func()sdfRecord1{return SdfNativeTo16(message,0)}();SdfArg1:=func()[]sdfRecord6{return SdfNativeTo10(edits,0)}();SdfResultValue:=sdfNativeSdfFF1_56_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e019_make_5fSuggestedFix(SdfArg0,SdfArg1);return SdfNativeFrom19(SdfResultValue,0)}
func MakeTextEdit(location SdfDepprovenance.Location,replacement string)TextEdit{SdfArg0:=func()sdfRecord4{return SdfNativeTo25(location,0)}();SdfArg1:=func()string{return SdfNativeTo1(replacement,0)}();SdfResultValue:=sdfNativeSdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_make_5fTextEdit(SdfArg0,SdfArg1);return SdfNativeFrom18(SdfResultValue,0)}
func RenderHuman(diagnostics DiagnosticSet,snapshots []SourceSnapshot)SdfResult[string,string]{SdfArg0:=func()sdfRecord12{return SdfNativeTo21(diagnostics,0)}();SdfArg1:=func()[]sdfRecord9{return SdfNativeTo13(snapshots,0)}();SdfResultValue:=sdfNativeSdfFF1_51_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e014_render_5fhuman(SdfArg0,SdfArg1);return SdfFrom14(SdfResultValue,0)}
func RenderJson(diagnostics DiagnosticSet,snapshots []SourceSnapshot)SdfResult[string,string]{SdfArg0:=func()sdfRecord12{return SdfNativeTo21(diagnostics,0)}();SdfArg1:=func()[]sdfRecord9{return SdfNativeTo13(snapshots,0)}();SdfResultValue:=sdfNativeSdfFF1_50_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e013_render_5fjson(SdfArg0,SdfArg1);return SdfFrom14(SdfResultValue,0)}
func WriteConsole(text string)struct{}{SdfArg0:=func()string{return SdfNativeTo1(text,0)}();SdfResultValue:=sdfNativeSdfFF1_52_E3_17_sdf_2ecore_2ddiag9_0_2e1_2e015_write_5fconsole(SdfArg0);return SdfFrom0(SdfResultValue,0)}

