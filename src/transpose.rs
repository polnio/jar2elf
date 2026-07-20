use crate::{
    class::{Class, Constant, ConstantIndex},
    ir,
};
use anyhow::{Context as _, Result};
use byteorder::ReadBytesExt as _;
use num_enum::TryFromPrimitive;

const MAIN_METHOD_NAME: &str = "main";
const MAIN_METHOD_DESCRIPTOR: &str = "([Ljava/lang/String;)V";

#[derive(Debug, Clone, PartialEq, Eq, TryFromPrimitive)]
#[repr(u8)]
enum Instruction {
    LDC = 0x12,
    Return = 0xB1,
    GetStatic = 0xB2,
    InvokeVirtual = 0xB6,
}

enum StackItem<'a> {
    Path(Vec<&'a str>),
    String(&'a str),
}

struct Transposer<'a> {
    class: &'a Class,
    stack: Vec<StackItem<'a>>,
    outout: Vec<ir::Instruction>,
}
impl<'a> Transposer<'a> {
    fn new(class: &'a Class) -> Self {
        let stack = Vec::new();
        let outout = Vec::new();
        Self {
            class,
            stack,
            outout,
        }
    }

    fn transpose(&mut self) -> Result<()> {
        let main_method = self
            .class
            .get_method(MAIN_METHOD_NAME, MAIN_METHOD_DESCRIPTOR)
            .context("No main method found")?;

        let code = self
            .class
            .get_and_parse_method_code(main_method)
            .context("Failed to parse main method code")?;

        let mut code = code.code.as_slice();
        while !code.is_empty() {
            self.transpose_instruction(&mut code)?;
        }

        Ok(())
    }

    fn transpose_instruction(&mut self, code: &mut &[u8]) -> Result<()> {
        let instruction = code.read_u8().context("Failed to read instruction")?;
        let instruction = Instruction::try_from(instruction)
            .with_context(|| format!("Invalid instruction: {}", instruction))?;
        match instruction {
            Instruction::LDC => self.transpose_ldc(code),
            Instruction::Return => self.transpose_return(code),
            Instruction::GetStatic => self.transpose_getstatic(code),
            Instruction::InvokeVirtual => self.transpose_invokevirtual(code),
        }
    }

    fn transpose_ldc(&mut self, code: &mut &[u8]) -> Result<()> {
        let index = code.read_u8().context("Failed to read index")?;
        let index = ConstantIndex::try_new(index.into()).context("Invalid index")?;
        let constant = self
            .class
            .get_constant(index)
            .context("Failed to get constant")?;

        match constant {
            Constant::String { string_index } => {
                let value = self
                    .class
                    .resolve_value(*string_index)
                    .context("Failed to get string constant")?;
                self.stack.push(StackItem::String(value));
                Ok(())
            }
            _ => Err(anyhow::anyhow!("Invalid constant"))?,
        }
    }

    fn transpose_return(&mut self, _code: &mut &[u8]) -> Result<()> {
        self.outout.push(ir::Instruction::Ret);
        Ok(())
    }

    fn transpose_getstatic(&mut self, code: &mut &[u8]) -> Result<()> {
        let indexbyte1 = code.read_u8().context("Failed to read indexbyte1")?;
        let indexbyte2 = code.read_u8().context("Failed to read indexbyte2")?;
        let index = (indexbyte1 as u16) << 8 | indexbyte2 as u16;
        let index = ConstantIndex::try_new(index).context("Invalid index")?;

        let (class_name, field_name, _ty) = self
            .class
            .resolve_field(index)
            .context("Failed to resolve field")?;

        self.stack
            .push(StackItem::Path(vec![class_name, field_name]));

        Ok(())
    }

    fn transpose_invokevirtual(&mut self, code: &mut &[u8]) -> Result<()> {
        let indexbyte1 = code.read_u8().context("Failed to read indexbyte1")?;
        let indexbyte2 = code.read_u8().context("Failed to read indexbyte2")?;
        let index = (indexbyte1 as u16) << 8 | indexbyte2 as u16;
        let index = ConstantIndex::try_new(index).context("Invalid index")?;
        let (class_name, method_name, _ty) = self
            .class
            .resolve_method(index)
            .context("Failed to resolve method")?;

        if class_name == "java/io/PrintStream" && method_name == "println" {
            let value = self.stack.pop().context("No value on stack")?;
            let stream = self.stack.pop().context("No file on stack")?;
            let string = match value {
                StackItem::String(string) => string,
                _ => unimplemented!(),
            };
            let file = match stream {
                StackItem::Path(path) => match path.as_slice() {
                    &["java/lang/System", "in"] => ir::File::Stdin,
                    &["java/lang/System", "out"] => ir::File::Stdout,
                    &["java/lang/System", "err"] => ir::File::Stderr,
                    _ => unimplemented!(),
                },
                _ => unimplemented!(),
            };
            let string = format!("{}\n", string);
            self.outout.push(ir::Instruction::Write(file, string));
            Ok(())
        } else {
            todo!()
        }
    }
}

pub fn transpose(class: &Class) -> Result<Vec<ir::Instruction>> {
    let mut transposer = Transposer::new(class);
    transposer.transpose()?;
    Ok(transposer.outout)
}
