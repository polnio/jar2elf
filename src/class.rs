use anyhow::{Context as _, Result, bail};
use bitflags::bitflags;
use byteorder::{BigEndian, ReadBytesExt as _};
use derive_more::IsVariant;
use num_enum::TryFromPrimitive;
use std::io::Read;
use std::num::NonZeroU16;

#[derive(Debug, Clone, PartialEq)]
pub struct Class {
    pub version: Version,
    pub constant_pool: Vec<Constant>,
    pub access_flags: AccessFlags,
    pub this_class: ConstantIndex,
    pub super_class: Option<ConstantIndex>,
    pub interfaces: Vec<ConstantIndex>,
    pub fields: Vec<Field>,
    pub methods: Vec<Method>,
    pub attributes: Vec<Attribute>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Version {
    pub major: u16,
    pub minor: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstantIndex(pub NonZeroU16);

#[derive(Debug, Clone, PartialEq, Eq, TryFromPrimitive)]
#[repr(u8)]
pub enum ConstantTag {
    Class = 7,
    Fieldref = 9,
    Methodref = 10,
    InterfaceMethodref = 11,
    String = 8,
    Integer = 3,
    Float = 4,
    Long = 5,
    Double = 6,
    NameAndType = 12,
    Utf8 = 1,
    MethodHandle = 15,
    MethodType = 16,
    InvokeDynamic = 18,
}
#[allow(unused)]
#[derive(Debug, Clone, PartialEq, IsVariant)]
pub enum Constant {
    Class {
        name_index: ConstantIndex,
    },
    Fieldref {
        class_index: ConstantIndex,
        name_and_type_index: ConstantIndex,
    },
    Methodref {
        class_index: ConstantIndex,
        name_and_type_index: ConstantIndex,
    },
    InterfaceMethodref {
        class_index: ConstantIndex,
        name_and_type_index: ConstantIndex,
    },
    String {
        string_index: ConstantIndex,
    },
    Integer {
        value: i32,
    },
    Float {
        value: f32,
    },
    Long,
    Double,
    NameAndType {
        name_index: ConstantIndex,
        descriptor_index: ConstantIndex,
    },
    Utf8 {
        value: String,
    },
    MethodHandle,
    MethodType,
    InvokeDynamic,
}

bitflags! {
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct AccessFlags: u16 {
        /// Declared public; may be accessed from outside its package.
        const PUBLIC = 0x0001;
        /// Declared private; usable only within the defining class.
        const PRIVATE = 0x0002;
        /// Declared protected; may be accessed within subclasses
        const PROTECTED = 0x0004;
        /// Declared static.
        const STATIC = 0x0008;
        /// Declared final; no subclasses allowed.
        const FINAL = 0x0010;
        /// Treat superclass methods specially when invoked by the invokespecial instruction.
        const SUPER = 0x0020;
        /// Declared volatile; cannot be cached.
        const VOLATILE = 0x0040;
        /// Declared transient; not written or read by a persistent object manager.
        const TRANSIENT = 0x0080;
        /// Is an interface, not a class.
        const INTERFACE = 0x0200;
        /// Declared abstract; must not be instantiated.
        const ABSTRACT = 0x0400;
        /// Declared synthetic; not present in the source code.
        const SYNTHETIC = 0x1000;
        /// Declared as an annotation type.
        const ANNOTATION = 0x2000;
        /// Declared as an enum type.
        const ENUM = 0x4000;

        // const _ = !0;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    access_flags: AccessFlags,
    name_index: ConstantIndex,
    descriptor_index: ConstantIndex,
    attributes: Vec<Attribute>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    name_index: ConstantIndex,
    info: Vec<u8>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Code {
    pub max_stack: u16,
    pub max_locals: u16,
    pub code: Vec<u8>,
    pub exceptions: Vec<Exception>,
    pub attributes: Vec<Attribute>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exception {
    start_pc: u16,
    end_pc: u16,
    handler_pc: u16,
    catch_type: Option<ConstantIndex>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Method {
    access_flags: AccessFlags,
    name_index: ConstantIndex,
    descriptor_index: ConstantIndex,
    attributes: Vec<Attribute>,
}

impl Class {
    fn parse(mut r: impl Read) -> Result<Self> {
        let magic = r.read_u32::<BigEndian>().context("Failed to read magic")?;
        if magic != 0xCAFEBABE {
            bail!("Invalid magic number");
        }

        let version = Version::parse(&mut r).context("Failed to read version")?;

        let constant_pool_count = r
            .read_u16::<BigEndian>()
            .context("Failed to read constant pool count")?;

        let constant_pool = (0..constant_pool_count - 1)
            .map(|_| Constant::parse(&mut r))
            .collect::<Result<Vec<_>>>()
            .context("Failed to read constant pool")?;

        let access_flags = r
            .read_u16::<BigEndian>()
            .context("Failed to read access flags")?;
        let access_flags = AccessFlags::from_bits(access_flags).context("Invalid access flags")?;

        let this_class = r
            .read_u16::<BigEndian>()
            .context("Failed to read this class")?;
        let this_class =
            ConstantIndex::try_new(this_class).context("Invalid `this` class index")?;

        // Self::get_constant(&constant_pool, this_class)
        //     .with_context(|| format!("`this` class index not found: {}", this_class.0))?
        //     .is_class()
        //     .then_some(())
        //     .with_context(|| format!("`this` class index is not a class: {}", this_class.0))?;

        let super_class = r
            .read_u16::<BigEndian>()
            .context("Failed to read super class")?;
        let super_class = ConstantIndex::try_new(super_class);

        // if let Some(super_class) = super_class {
        //     Self::get_constant(&constant_pool, super_class)
        //         .with_context(|| format!("`super` class index not found: {}", super_class.0))?
        //         .is_class()
        //         .then_some(())
        //         .with_context(|| {
        //             format!("`super` class index is not a class: {}", super_class.0)
        //         })?;
        // }

        let interfaces_count = r
            .read_u16::<BigEndian>()
            .context("Failed to read interfaces count")?;

        let interfaces = (0..interfaces_count)
            .map(|_| {
                let interface_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read interface")?;
                let interface_index =
                    ConstantIndex::try_new(interface_index).context("Invalid interface")?;
                // if Self::get_constant(&constant_pool, interface_index)
                //     .is_none_or(|c| !matches!(c, Constant::Class { .. }))
                // {
                //     bail!("Invalid interface index");
                // }
                Ok(interface_index)
            })
            .collect::<Result<Vec<_>>>()
            .context("Failed to read interfaces")?;

        let fields_count = r
            .read_u16::<BigEndian>()
            .context("Failed to read fields count")?;

        let fields = (0..fields_count)
            .map(|_| Field::parse(&mut r))
            .collect::<Result<Vec<_>>>()
            .context("Failed to read fields")?;

        let methods_count = r
            .read_u16::<BigEndian>()
            .context("Failed to read methods count")?;

        let methods = (0..methods_count)
            .map(|_| Method::parse(&mut r))
            .collect::<Result<Vec<_>>>()
            .context("Failed to read methods")?;

        let attributes_count = r
            .read_u16::<BigEndian>()
            .context("Failed to read attributes count")?;

        let attributes = (0..attributes_count)
            .map(|_| Attribute::parse(&mut r))
            .collect::<Result<Vec<_>>>()
            .context("Failed to read attributes")?;

        Ok(Self {
            version,
            constant_pool,
            access_flags,
            this_class,
            super_class,
            interfaces,
            fields,
            methods,
            attributes,
        })
    }

    // fn check_constant_pool(pool: &[Constant]) -> Result<()> {
    //     todo!()
    // }

    pub fn get_constant(&self, index: ConstantIndex) -> Option<&Constant> {
        self.constant_pool.get(index.0.get() as usize - 1)
    }

    pub fn get_method(&self, name: &str, descriptor: &str) -> Option<&Method> {
        self.methods.iter().find(|m| {
            let Constant::Utf8 { value } = self.get_constant(m.name_index).unwrap() else {
                unreachable!();
            };
            if value != name {
                return false;
            }
            let Constant::Utf8 { value } = self.get_constant(m.descriptor_index).unwrap() else {
                unreachable!();
            };
            if value != descriptor {
                return false;
            }
            true
        })
    }

    fn get_attribute<'a>(&'a self, attrs: &'a [Attribute], name: &str) -> Option<&'a Attribute> {
        attrs.iter().find(|a| {
            let Constant::Utf8 { value } = self.get_constant(a.name_index).unwrap() else {
                unreachable!()
            };
            value == name
        })
    }

    pub fn get_and_parse_method_code(&self, method: &Method) -> Result<Code> {
        let attribute = self
            .get_attribute(&method.attributes, "Code")
            .context("No code attribute")?;

        let mut bytes = attribute.info.as_slice();
        let code = Code::parse(&mut bytes).context("Failed to parse code")?;
        Ok(code)
    }

    pub fn resolve_value(&self, index: ConstantIndex) -> Result<&str> {
        let constant = self.get_constant(index).context("Failed to get constant")?;
        let Constant::Utf8 { value } = constant else {
            bail!("Invalid constant");
        };
        Ok(value)
    }

    fn resolve_ref(
        &self,
        class_index: ConstantIndex,
        name_and_type_index: ConstantIndex,
    ) -> Result<(&str, &str, &str)> {
        let class = self
            .get_constant(class_index)
            .context("Failed to get class constant")?;

        let name_and_type = self
            .get_constant(name_and_type_index)
            .context("Failed to get name and type constant")?;

        let Constant::Class {
            name_index: class_ni,
        } = *class
        else {
            bail!("Invalid class constant");
        };

        let Constant::NameAndType {
            name_index: field_ni,
            descriptor_index,
        } = *name_and_type
        else {
            bail!("Invalid name and type constant");
        };

        let class_name = self
            .resolve_value(class_ni)
            .context("Failed to get class name")?;

        let ref_name = self
            .resolve_value(field_ni)
            .context("Failed to get field name")?;

        let descriptor = self
            .resolve_value(descriptor_index)
            .context("Failed to get descriptor")?;

        Ok((class_name, ref_name, descriptor))
    }

    pub fn resolve_field(&self, index: ConstantIndex) -> Result<(&str, &str, &str)> {
        let constant = self.get_constant(index).context("Failed to get constant")?;
        let Constant::Fieldref {
            class_index,
            name_and_type_index,
        } = *constant
        else {
            bail!("Invalid constant");
        };
        self.resolve_ref(class_index, name_and_type_index)
    }

    pub fn resolve_method(&self, index: ConstantIndex) -> Result<(&str, &str, &str)> {
        let constant = self.get_constant(index).context("Failed to get constant")?;
        let Constant::Methodref {
            class_index,
            name_and_type_index,
        } = *constant
        else {
            bail!("Invalid constant");
        };
        self.resolve_ref(class_index, name_and_type_index)
    }
}

impl Version {
    fn parse(mut r: impl Read) -> Result<Self> {
        let major = r
            .read_u16::<BigEndian>()
            .context("Failed to read major version")?;
        let minor = r
            .read_u16::<BigEndian>()
            .context("Failed to read minor version")?;
        Ok(Self { major, minor })
    }
}

impl Constant {
    fn parse(mut r: impl Read) -> Result<Self> {
        let tag = r.read_u8().context("Failed to read tag")?;
        let tag = ConstantTag::try_from(tag).context("Invalid tag")?;
        match tag {
            ConstantTag::Class => {
                let name_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read name index")?;
                let name_index =
                    ConstantIndex::try_new(name_index).context("Invalid name index")?;
                Ok(Self::Class { name_index })
            }
            ConstantTag::Fieldref => {
                let class_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read class index")?;
                let class_index =
                    ConstantIndex::try_new(class_index).context("Invalid class index")?;
                let name_and_type_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read name and type index")?;
                let name_and_type_index = ConstantIndex::try_new(name_and_type_index)
                    .context("Invalid name and type index")?;
                Ok(Self::Fieldref {
                    class_index,
                    name_and_type_index,
                })
            }
            ConstantTag::Methodref => {
                let class_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read class index")?;
                let class_index =
                    ConstantIndex::try_new(class_index).context("Invalid class index")?;
                let name_and_type_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read name and type index")?;
                let name_and_type_index = ConstantIndex::try_new(name_and_type_index)
                    .context("Invalid name and type index")?;
                Ok(Self::Methodref {
                    class_index,
                    name_and_type_index,
                })
            }
            ConstantTag::InterfaceMethodref => {
                let class_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read class index")?;
                let class_index =
                    ConstantIndex::try_new(class_index).context("Invalid class index")?;
                let name_and_type_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read name and type index")?;
                let name_and_type_index = ConstantIndex::try_new(name_and_type_index)
                    .context("Invalid name and type index")?;
                Ok(Self::InterfaceMethodref {
                    class_index,
                    name_and_type_index,
                })
            }
            ConstantTag::String => {
                let string_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read string index")?;
                let string_index =
                    ConstantIndex::try_new(string_index).context("Failed to read string index")?;
                Ok(Self::String { string_index })
            }
            ConstantTag::Integer => todo!(),
            ConstantTag::Float => todo!(),
            ConstantTag::Long => todo!(),
            ConstantTag::Double => todo!(),
            ConstantTag::NameAndType => {
                let name_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read name index")?;
                let name_index =
                    ConstantIndex::try_new(name_index).context("Invalid name index")?;
                let descriptor_index = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read descriptor index")?;
                let descriptor_index =
                    ConstantIndex::try_new(descriptor_index).context("Invalid descriptor index")?;
                Ok(Self::NameAndType {
                    name_index,
                    descriptor_index,
                })
            }
            ConstantTag::Utf8 => {
                let length = r.read_u16::<BigEndian>().context("Failed to read length")?;
                let mut bytes = vec![0; length as usize];
                r.read_exact(&mut bytes).context("Failed to read bytes")?;
                let value = String::from_utf8(bytes).context("Invalid utf8")?;
                Ok(Self::Utf8 { value })
            }
            ConstantTag::MethodHandle => todo!(),
            ConstantTag::MethodType => todo!(),
            ConstantTag::InvokeDynamic => todo!(),
        }
    }
}

impl Field {
    fn parse(mut r: impl Read) -> Result<Self> {
        let access_flags = r
            .read_u16::<BigEndian>()
            .context("Failed to read access flags")?;
        let access_flags = AccessFlags::from_bits(access_flags).context("Invalid access flags")?;

        let name_index = r
            .read_u16::<BigEndian>()
            .context("Failed to read name index")?;
        let name_index = ConstantIndex::try_new(name_index).context("Invalid name index")?;

        let descriptor_index = r
            .read_u16::<BigEndian>()
            .context("Failed to read descriptor index")?;
        let descriptor_index =
            ConstantIndex::try_new(descriptor_index).context("Invalid descriptor index")?;

        let attributes_count = r
            .read_u16::<BigEndian>()
            .context("Failed to read attributes count")?;

        let attributes = (0..attributes_count)
            .map(|_| Attribute::parse(&mut r))
            .collect::<Result<Vec<_>>>()
            .context("Failed to read attributes")?;

        Ok(Self {
            access_flags,
            name_index,
            descriptor_index,
            attributes,
        })
    }
}

impl Attribute {
    fn parse(mut r: impl Read) -> Result<Self> {
        let name_index = r
            .read_u16::<BigEndian>()
            .context("Failed to read name index")?;
        let name_index = ConstantIndex::try_new(name_index).context("Invalid name index")?;

        let info_length = r
            .read_u32::<BigEndian>()
            .context("Failed to read info length")?;
        let mut info = vec![0; info_length as usize];
        r.read_exact(&mut info).context("Failed to read info")?;

        Ok(Self { name_index, info })
    }
}

impl Method {
    fn parse(mut r: impl Read) -> Result<Self> {
        let access_flags = r
            .read_u16::<BigEndian>()
            .context("Failed to read access flags")?;
        dbg!(access_flags);
        let access_flags = AccessFlags::from_bits(access_flags).context("Invalid access flags")?;

        let name_index = r
            .read_u16::<BigEndian>()
            .context("Failed to read name index")?;
        let name_index = ConstantIndex::try_new(name_index).context("Invalid name index")?;

        let descriptor_index = r
            .read_u16::<BigEndian>()
            .context("Failed to read descriptor index")?;
        let descriptor_index =
            ConstantIndex::try_new(descriptor_index).context("Invalid descriptor index")?;

        let attributes_count = r
            .read_u16::<BigEndian>()
            .context("Failed to read attributes count")?;

        let attributes = (0..attributes_count)
            .map(|_| Attribute::parse(&mut r))
            .collect::<Result<Vec<_>>>()
            .context("Failed to read attributes")?;

        Ok(Self {
            access_flags,
            name_index,
            descriptor_index,
            attributes,
        })
    }
}

impl Code {
    fn parse(mut r: impl Read) -> Result<Self> {
        let max_stack = r
            .read_u16::<BigEndian>()
            .context("Failed to read max stack")?;

        let max_locals = r
            .read_u16::<BigEndian>()
            .context("Failed to read max locals")?;

        let code_length = r
            .read_u32::<BigEndian>()
            .context("Failed to read code length")?;
        let mut code = vec![0; code_length as usize];
        r.read_exact(&mut code).context("Failed to read code")?;

        let exceptions_length = r
            .read_u16::<BigEndian>()
            .context("Failed to read exception table length")?;

        let exceptions = (0..exceptions_length)
            .map(|_| {
                let start_pc = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read start pc")?;
                let end_pc = r.read_u16::<BigEndian>().context("Failed to read end pc")?;
                let handler_pc = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read handler pc")?;
                let catch_type = r
                    .read_u16::<BigEndian>()
                    .context("Failed to read catch type")?;
                Ok(Exception {
                    start_pc,
                    end_pc,
                    handler_pc,
                    catch_type: ConstantIndex::try_new(catch_type),
                })
            })
            .collect::<Result<Vec<_>>>()
            .context("Failed to read exceptions")?;

        let attributes_count = r
            .read_u16::<BigEndian>()
            .context("Failed to read attributes count")?;

        let attributes = (0..attributes_count)
            .map(|_| Attribute::parse(&mut r))
            .collect::<Result<Vec<_>>>()
            .context("Failed to read attributes")?;

        Ok(Self {
            max_stack,
            max_locals,
            code,
            exceptions,
            attributes,
        })
    }
}

impl ConstantIndex {
    pub fn try_new(index: u16) -> Option<Self> {
        NonZeroU16::new(index).map(Self)
    }
}

#[inline]
pub fn parse(r: impl Read) -> Result<Class> {
    Class::parse(r)
}
