               #[unsafe(no_mangle)]
#[used]
pub static D3D12SDKVersion: u32 = 621;

  #[repr(transparent)]
pub struct Path(*const u8);
unsafe impl Sync for Path {}

#[unsafe(no_mangle)]
#[used]
pub static D3D12SDKPath: Path = Path(c".\\D3D12\\".as_ptr().cast());
