use super::{DiagnosticDto, LocationDto, diagnostics_dto, location};
use compiler_core::{
    quadruple::{
        CallTarget, ClassId, FieldId, Function, Operand, Operation, QuadrupleProgram, StaticId,
        Temporary, ValueType,
    },
    source::{SourceMap, Span},
};
use serde::Serialize;

const MAX_QUADRUPLES: usize = 20_000;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NativeInspectionDto {
    pub quadruples: Vec<QuadrupleDto>,
    pub truncated: bool,
    pub assembly: Option<String>,
    pub diagnostics: Vec<DiagnosticDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct QuadrupleDto {
    pub function: String,
    pub operation: String,
    pub arg1: String,
    pub arg2: String,
    pub result: String,
    pub value_type: Option<String>,
    pub location: LocationDto,
}

pub(crate) fn native_inspection_dto(source: &str, fallback: &str) -> NativeInspectionDto {
    let compiled = compiler_core::compile_quadruples(source);
    let mut diagnostics = compiled.diagnostics;
    let Some(program) = compiled.program else {
        return NativeInspectionDto {
            diagnostics: diagnostics_dto(&diagnostics, &compiled.sources, fallback),
            ..NativeInspectionDto::default()
        };
    };
    let (quadruples, truncated) = quadruples_dto(&program, &compiled.sources, fallback);
    let assembly = match compiler_core::emit_arm64(&program) {
        Ok(assembly) => Some(assembly),
        Err(diagnostic) => {
            diagnostics.push(diagnostic);
            None
        }
    };
    NativeInspectionDto {
        quadruples,
        truncated,
        assembly,
        diagnostics: diagnostics_dto(&diagnostics, &compiled.sources, fallback),
    }
}

fn quadruples_dto(
    program: &QuadrupleProgram,
    sources: &SourceMap,
    fallback: &str,
) -> (Vec<QuadrupleDto>, bool) {
    let names = Names::new(program, sources);
    let mut rows = Vec::new();
    for function in &program.functions {
        for quadruple in &function.code {
            if rows.len() == MAX_QUADRUPLES {
                return (rows, true);
            }
            let (operation, arg1, arg2, result, value_type) =
                format_operation(&names, function, &quadruple.operation);
            rows.push(QuadrupleDto {
                function: function.name.clone(),
                operation,
                arg1,
                arg2,
                result,
                value_type,
                location: location(sources, quadruple.span, fallback),
            });
        }
    }
    (rows, false)
}

type Row = (String, String, String, String, Option<String>);

struct Names<'a> {
    program: &'a QuadrupleProgram,
    fields: Vec<String>,
    statics: Vec<String>,
}

impl<'a> Names<'a> {
    fn new(program: &'a QuadrupleProgram, sources: &SourceMap) -> Self {
        let declared = |span: Span, fallback: String| {
            sources
                .source(span.source)
                .and_then(|text| text.get(span.start..span.end))
                .and_then(|text| {
                    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                        .find(|word| {
                            !word.is_empty() && !matches!(*word, "pub" | "let" | "mut" | "static")
                        })
                })
                .map_or(fallback, str::to_owned)
        };
        Self {
            program,
            fields: program
                .fields
                .iter()
                .enumerate()
                .map(|(index, field)| declared(field.span, format!("campo{index}")))
                .collect(),
            statics: program
                .statics
                .iter()
                .enumerate()
                .map(|(index, item)| declared(item.span, format!("estatico{index}")))
                .collect(),
        }
    }

    fn class(&self, class: ClassId) -> String {
        self.program.classes[class.0]
            .constructor
            .and_then(|constructor| self.program.functions[constructor.0].name.split('.').next())
            .map_or_else(|| format!("Clase{}", class.0), str::to_owned)
    }

    fn field(&self, field: FieldId) -> String {
        let owner = self.program.fields[field.0].owner;
        format!("{}.{}", self.class(owner), self.fields[field.0])
    }

    fn static_field(&self, id: StaticId) -> String {
        let owner = self.program.statics[id.0].owner;
        format!("{}.{}", self.class(owner), self.statics[id.0])
    }

    fn operand(&self, value: Operand) -> String {
        match value {
            Operand::I32(value) => value.to_string(),
            Operand::F64(value) => value.to_string(),
            Operand::Bool(value) => value.to_string(),
            Operand::String(value) => format!("{:?}", self.program.strings[value.0]),
            Operand::Receiver { .. } => "this".into(),
            Operand::Parameter { index, .. } => format!("p{index}"),
            Operand::Temporary(value) => temporary(value),
        }
    }

    fn call_target(&self, target: CallTarget) -> String {
        match target {
            CallTarget::Function(value) => self.program.functions[value.0].name.clone(),
            CallTarget::Constructor(value) => self.class(value),
            CallTarget::Runtime(value) => self.program.runtime_functions[value.0].name.clone(),
            CallTarget::BoundMethod(value) => temporary(value),
        }
    }
}

fn format_operation(names: &Names, function: &Function, operation: &Operation) -> Row {
    let binary = |name: &str, left: Operand, right: Operand, result: Temporary| {
        (
            name.into(),
            names.operand(left),
            names.operand(right),
            temporary(result),
            Some(value_type(result.ty)),
        )
    };
    let unary = |name: &str, value: Operand, result: Temporary| {
        (
            name.into(),
            names.operand(value),
            String::new(),
            temporary(result),
            Some(value_type(result.ty)),
        )
    };
    match operation {
        Operation::Add {
            left,
            right,
            result,
        } => binary("ADD", *left, *right, *result),
        Operation::Sub {
            left,
            right,
            result,
        } => binary("SUB", *left, *right, *result),
        Operation::Mul {
            left,
            right,
            result,
        } => binary("MUL", *left, *right, *result),
        Operation::Div {
            left,
            right,
            result,
        } => binary("DIV", *left, *right, *result),
        Operation::Mod {
            left,
            right,
            result,
        } => binary("MOD", *left, *right, *result),
        Operation::Pow {
            left,
            right,
            result,
        } => binary("POW", *left, *right, *result),
        Operation::Eq {
            left,
            right,
            result,
        } => binary("EQ", *left, *right, *result),
        Operation::Ne {
            left,
            right,
            result,
        } => binary("NE", *left, *right, *result),
        Operation::Lt {
            left,
            right,
            result,
        } => binary("LT", *left, *right, *result),
        Operation::Le {
            left,
            right,
            result,
        } => binary("LE", *left, *right, *result),
        Operation::Gt {
            left,
            right,
            result,
        } => binary("GT", *left, *right, *result),
        Operation::Neg {
            operand: value,
            result,
        } => unary("NEG", *value, *result),
        Operation::Not {
            operand: value,
            result,
        } => unary("NOT", *value, *result),
        Operation::Copy { source, result } => unary("COPY", *source, *result),
        Operation::I32ToF64 { source, result } => unary("I32_TO_F64", *source, *result),
        Operation::LoadLocal { local, result } => (
            "COPY".into(),
            local_name(local.index),
            String::new(),
            temporary(*result),
            Some(value_type(result.ty)),
        ),
        Operation::StoreLocal { local, value } => (
            "COPY".into(),
            names.operand(*value),
            String::new(),
            local_name(local.index),
            Some(value_type(local.ty)),
        ),
        Operation::Label(label) => (
            "LABEL".into(),
            String::new(),
            String::new(),
            label_name(label.0),
            None,
        ),
        Operation::Jump(label) => (
            "JUMP".into(),
            String::new(),
            String::new(),
            label_name(label.0),
            None,
        ),
        Operation::JumpIfFalse { condition, target } => (
            "JUMP_IF_FALSE".into(),
            names.operand(*condition),
            String::new(),
            label_name(target.0),
            None,
        ),
        Operation::Param { index, value, .. } => (
            "PARAM".into(),
            names.operand(*value),
            index.to_string(),
            String::new(),
            Some(value_type(value.ty())),
        ),
        Operation::Call {
            call,
            target,
            result,
        } => (
            "CALL".into(),
            names.call_target(*target),
            function
                .code
                .iter()
                .filter(|quad| matches!(quad.operation, Operation::Param { call: id, .. } if id == *call))
                .count()
                .to_string(),
            result.map_or_else(String::new, temporary),
            result.map(|value| value_type(value.ty)),
        ),
        Operation::Return(value) => (
            "RETURN".into(),
            value.map_or_else(String::new, |value| names.operand(value)),
            String::new(),
            String::new(),
            value.map(|value| value_type(value.ty())),
        ),
        Operation::GetField {
            owner,
            field,
            result,
        } => (
            "GET_FIELD".into(),
            names.operand(*owner),
            names.field(*field),
            temporary(*result),
            Some(value_type(result.ty)),
        ),
        Operation::SetField {
            owner,
            field,
            value,
        } => (
            "SET_FIELD".into(),
            names.operand(*value),
            names.field(*field),
            names.operand(*owner),
            Some(value_type(value.ty())),
        ),
        Operation::GetStatic { static_, result } => (
            "GET_STATIC".into(),
            names.class(names.program.statics[static_.0].owner),
            names.static_field(*static_),
            temporary(*result),
            Some(value_type(result.ty)),
        ),
        Operation::SetStatic { static_, value } => (
            "SET_STATIC".into(),
            names.operand(*value),
            names.static_field(*static_),
            names.class(names.program.statics[static_.0].owner),
            Some(value_type(value.ty())),
        ),
        Operation::BindMethod {
            receiver,
            method,
            result,
        } => (
            "BIND_METHOD".into(),
            names.operand(*receiver),
            names.program.functions[method.0].name.clone(),
            temporary(*result),
            Some(value_type(result.ty)),
        ),
        Operation::NewArray { len, fill, result } => (
            "NEW_ARRAY".into(),
            names.operand(*len),
            names.operand(*fill),
            temporary(*result),
            Some(value_type(result.ty)),
        ),
        Operation::GetIndex {
            array,
            index,
            result,
        } => (
            "GET_INDEX".into(),
            names.operand(*array),
            names.operand(*index),
            temporary(*result),
            Some(value_type(result.ty)),
        ),
        Operation::SetIndex {
            array,
            index,
            value,
        } => (
            "SET_INDEX".into(),
            names.operand(*value),
            names.operand(*index),
            names.operand(*array),
            Some(value_type(value.ty())),
        ),
        Operation::ArrayLen { array, result } => (
            "ARRAY_LEN".into(),
            names.operand(*array),
            String::new(),
            temporary(*result),
            Some(value_type(result.ty)),
        ),
        Operation::Halt => (
            "HALT".into(),
            String::new(),
            String::new(),
            String::new(),
            None,
        ),
        Operation::Trap(diagnostic) => (
            "TRAP".into(),
            diagnostic.code.clone(),
            diagnostic.message.clone(),
            String::new(),
            None,
        ),
    }
}

fn temporary(value: Temporary) -> String {
    format!("t{}", value.index + 1)
}

fn local_name(index: usize) -> String {
    format!("v{index}")
}

fn value_type(value: ValueType) -> String {
    match value {
        ValueType::I32 => "i32".into(),
        ValueType::F64 => "f64".into(),
        ValueType::Bool => "bool".into(),
        ValueType::Str => "str".into(),
        ValueType::Object(class) => format!("object#{}", class.0),
        ValueType::BoundMethod(function) => format!("bound-method#{}", function.0),
        ValueType::Array(element) => format!("[{}]", value_type(element.value_type())),
        ValueType::Void => "void".into(),
    }
}

fn label_name(index: usize) -> String {
    format!("L{index}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_typed_rows_with_source_spans_and_assembly() {
        let dto = native_inspection_dto("let value: int := 2 + 3;", "lesson.itd");
        let add = dto.rows().find(|row| row.operation == "ADD").unwrap();
        assert_eq!(add.arg1, "2");
        assert_eq!(add.arg2, "3");
        assert_eq!(add.value_type.as_deref(), Some("i32"));
        assert_eq!(add.location.file, "lesson.itd");
        assert!(add.location.end > add.location.start);
        assert!(
            dto.assembly
                .as_deref()
                .is_some_and(|assembly| assembly.contains("_main"))
        );
    }

    #[test]
    fn formats_constructor_direct_and_bound_calls() {
        let dto = native_inspection_dto(
            "class Counter { pub fn this() {} pub fn read() -> int { return 1; } } let counter := Counter(); counter.read(); let read := counter.read; read();",
            "main.itd",
        );
        assert!(
            dto.quadruples
                .iter()
                .any(|row| row.operation == "CALL" && row.arg1 == "Counter")
        );
        assert!(
            dto.quadruples
                .iter()
                .any(|row| row.operation == "CALL" && row.arg1 == "Counter.read")
        );
        assert!(
            dto.quadruples
                .iter()
                .any(|row| row.operation == "BIND_METHOD")
        );
        assert!(
            dto.quadruples
                .iter()
                .any(|row| row.operation == "CALL" && row.arg1.starts_with("t"))
        );
    }

    #[test]
    fn formats_pdf_columns_with_readable_names() {
        let dto = native_inspection_dto(
            "class Counter { pub static let mut total: int := 0; pub let mut value: int := 0; pub fn this() {} } let c := Counter(); c.value = 5; Counter.total = 5; print(\"Hola\");",
            "main.itd",
        );
        let row = |operation: &str| dto.quadruples.iter().find(|row| row.operation == operation);
        let set_field = dto
            .quadruples
            .iter()
            .find(|row| row.operation == "SET_FIELD" && row.arg1 == "5")
            .unwrap();
        assert_eq!(set_field.arg2, "Counter.value");
        let set_static = dto
            .quadruples
            .iter()
            .find(|row| row.operation == "SET_STATIC" && row.arg1 == "5")
            .unwrap();
        assert_eq!(set_static.arg2, "Counter.total");
        assert_eq!(set_static.result, "Counter");
        let param = row("PARAM").unwrap();
        assert_eq!(param.arg2, "0");
        assert!(param.result.is_empty());
        let call = dto
            .quadruples
            .iter()
            .find(|row| row.operation == "CALL" && row.arg1 == "print")
            .unwrap();
        assert_eq!(call.arg2, "1");
        assert!(dto.quadruples.iter().any(|row| row.arg1 == "\"Hola\""));
        assert!(
            dto.quadruples
                .iter()
                .all(|row| !row.arg1.contains('#') && !row.result.contains('#'))
        );
    }

    #[test]
    fn formats_array_rows_with_pdf_style_columns() {
        let dto = native_inspection_dto(
            "let mut a := [1, 2]; a[0] = 7; print(to_string(a[1] + len(a)));",
            "main.itd",
        );
        let find = |name: &str| dto.quadruples.iter().find(|row| row.operation == name);
        let new_array = find("NEW_ARRAY").unwrap();
        assert_eq!(new_array.arg1, "2");
        assert_eq!(new_array.arg2, "0");
        assert_eq!(new_array.value_type.as_deref(), Some("[i32]"));
        let set = find("SET_INDEX").unwrap();
        assert!(set.result.starts_with('t'));
        assert!(find("GET_INDEX").is_some());
        assert!(find("ARRAY_LEN").unwrap().arg2.is_empty());
        assert!(dto.assembly.is_some());
    }

    #[test]
    fn reports_native_errors_without_ir_or_assembly() {
        let dto = native_inspection_dto("missing;", "main.itd");
        assert!(dto.quadruples.is_empty());
        assert!(dto.assembly.is_none());
        assert!(!dto.diagnostics.is_empty());
    }

    impl NativeInspectionDto {
        fn rows(&self) -> impl Iterator<Item = &QuadrupleDto> {
            self.quadruples.iter()
        }
    }
}
