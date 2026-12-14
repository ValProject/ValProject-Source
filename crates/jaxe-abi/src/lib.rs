  pub mod panel {
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Heading,
    Text,
    Dim,
         Value,
         Fixed,
         Now,
         Later,
         Rgb([u8; 3]),
}

 #[derive(Debug, Clone, PartialEq, Eq)]
pub enum Band {
    Plain,
         Title,
         Selected,
         Rule,
                   Bars(Vec<(u8, Tone)>),
                   Head,
                                  Meter { parts: Vec<(u16, [u8; 3])>, mark: Option<u16>, thick: u8 },
                   Canvas { tall: u16, dots: Vec<Dot> },
}

 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dot {
    pub x: u16,
    pub y: u16,
         pub size: u8,
    pub colour: [u8; 3],
}

 #[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub column: u16,
    pub text: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub band: Band,
    pub spans: Vec<Span>,
}

  #[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub columns: u16,
    pub rows: Vec<Row>,
}
}

pub mod page {
    use crate::panel::Tone;

   #[derive(Clone, Copy)]
pub struct OtherPage {
         pub view: fn() -> PageView,
         pub act: fn(label: &str, act: PageAct),
}

 #[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageAct {
         Press,
         Pick(String),
         Typed(String),
}

 #[derive(Debug, Clone, Default, PartialEq)]
pub struct PageView {
         pub about: String,
    pub rows: Vec<PageRow>,
              pub note: Option<(String, Tone)>,
}

 #[derive(Debug, Clone, PartialEq)]
pub struct PageRow {
    pub label: String,
    pub kind: PageKind,
    pub tone: Tone,
         pub when: (&'static str, Tone),
         pub about: String,
    pub effect: (String, Tone),
    pub state: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PageKind {
         Heading,
         Info(String),
         Button(String),
         Choice { picks: Vec<String>, at: usize },
         Typed,
}
}

pub mod regs {
  #[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Regs {
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rax: u64,
    pub flags: u64,
    pub ret: u64,
}

 pub type Before = unsafe extern "C" fn(*mut Regs);
}
