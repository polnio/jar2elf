#[derive(Debug, Clone, PartialEq, Eq)]
pub enum File {
    Stdin,
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Write(File, String),
    Ret,
}
