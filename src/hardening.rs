//! Fixed diagnostic security primitives, not a workload sandbox.
use std::io;
use crate::host::ProbeOutcome;
pub fn private_mountinfo(input:&str)->bool {
    let mut count=0;
    for line in input.lines(){
        let Some((head,_))=line.split_once(" - ") else{return false;};
        let fields:Vec<_>=head.split_whitespace().collect();
        if fields.len()<6 || fields[6..].iter().any(|v|v.starts_with("shared:")||v.starts_with("master:")||v.starts_with("propagate_from:")){return false;}
        count+=1;
    }
    count>0
}
pub fn bounding_and_ambient_zero(input:&str)->bool{
    ["CapBnd:","CapAmb:"].into_iter().all(|key|{
        let mut values=input.lines().filter_map(|line|line.strip_prefix(key));
        values.next().and_then(|v|u64::from_str_radix(v.trim(),16).ok())==Some(0)&&values.next().is_none()
    })
}
#[cfg(all(target_os="linux",target_arch="x86_64"))]
mod linux{
    use super::*;
    use std::{ffi::c_void,os::raw::{c_int,c_long,c_ulong,c_char},ptr,fs,process::Command};
    #[repr(C)] struct Filter{code:u16,jt:u8,jf:u8,k:u32}
    #[repr(C)] struct Program{len:u16,filter:*const Filter}
    unsafe extern "C"{
        fn syscall(n:c_long,...)->c_long;
        fn prctl(option:c_int,...)->c_int;
        fn fcntl(fd:c_int,cmd:c_int,...)->c_int;
        fn mount(source:*const c_char,target:*const c_char,kind:*const c_char,flags:c_ulong,data:*const c_void)->c_int;
        fn umount2(target:*const c_char,flags:c_int)->c_int;
    }
    fn checked(n:c_int)->io::Result<()>{if n==0{Ok(())}else{Err(io::Error::last_os_error())}}
    fn call(n:c_long)->io::Result<()>{if n==0{Ok(())}else{Err(io::Error::last_os_error())}}
    /// Dedicated diagnostic child only. No external command.
    pub fn fixed_policy_probe()->io::Result<ProbeOutcome>{
        let fd=unsafe{fcntl(1,1030,64 as c_int)};
        if fd<0{return Err(io::Error::last_os_error());}
        call(unsafe{syscall(436 as c_long,3u32,u32::MAX,0u32)})?;
        if unsafe{fcntl(fd,1)}!=-1||io::Error::last_os_error().raw_os_error()!=Some(9){return Err(io::Error::other("descriptor not closed"));}
        println!("FD_RANGE_CLOSED: descriptor rejected with EBADF");
        checked(unsafe{prctl(38,1 as c_ulong,0 as c_ulong,0 as c_ulong,0 as c_ulong)})?;
        // Native x86_64 only. Negative/positive control, NOT a sandbox allowlist.
        let bpf=[
            Filter{code:0x20,jt:0,jf:0,k:4},
            Filter{code:0x15,jt:1,jf:0,k:0xc000003e},
            Filter{code:0x06,jt:0,jf:0,k:0x80000000},
            Filter{code:0x20,jt:0,jf:0,k:0},
            Filter{code:0x35,jt:0,jf:1,k:0x40000000},
            Filter{code:0x06,jt:0,jf:0,k:0x80000000},
            Filter{code:0x15,jt:0,jf:1,k:110},
            Filter{code:0x06,jt:0,jf:0,k:0x00050001},
            Filter{code:0x06,jt:0,jf:0,k:0x7fff0000},
        ];
        let program=Program{len:bpf.len() as u16,filter:bpf.as_ptr()};
        if unsafe{syscall(110 as c_long)}<0{return Err(io::Error::last_os_error());}
        checked(unsafe{prctl(22,2 as c_ulong,&program as *const Program,0 as c_ulong,0 as c_ulong)})?;
        if unsafe{syscall(110 as c_long)}!=-1||io::Error::last_os_error().raw_os_error()!=Some(1)||unsafe{syscall(39 as c_long)}<=0{return Err(io::Error::other("seccomp controls failed"));}
        println!("SECCOMP_PROBE: getppid denied EPERM; getpid allowed");
        Ok(ProbeOutcome::Changed)
    }
    pub fn policy_parent()->io::Result<ProbeOutcome>{
        let s=Command::new(std::env::current_exe()?).arg("--internal-policy-probe").env_clear().status()?;
        if s.success(){Ok(ProbeOutcome::Changed)}else{Err(io::Error::other("policy diagnostic failed"))}
    }
    /// Called only after verified mount namespace creation.
    pub(crate) fn make_private()->io::Result<()>{
        checked(unsafe{mount(ptr::null(),c"/".as_ptr(),ptr::null(),(1<<14)|(1<<18),ptr::null())})?;
        if !private_mountinfo(&fs::read_to_string("/proc/self/mountinfo")?){return Err(io::Error::other("mount propagation not private"));}
        println!("PRIVATE_MOUNTS_CONFIRMED");
        Ok(())
    }
    pub(crate) fn drop_bounding()->io::Result<()>{
        let last=fs::read_to_string("/proc/sys/kernel/cap_last_cap")?.trim().parse::<u32>().map_err(|_|io::Error::other("invalid cap_last_cap"))?;
        if last>63{return Err(io::Error::other("unsupported capability range"));}
        for cap in 0..=last{checked(unsafe{prctl(24,cap as c_ulong,0 as c_ulong,0 as c_ulong,0 as c_ulong)})?;}
        checked(unsafe{prctl(47,4 as c_ulong,0 as c_ulong,0 as c_ulong,0 as c_ulong)})?;
        if !bounding_and_ambient_zero(&fs::read_to_string("/proc/self/status")?){return Err(io::Error::other("capability sets not empty"));}
        println!("BOUNDING_AMBIENT_ZERO");
        Ok(())
    }
    /// Fixed empty tmpfs root; only after private propagation is verified.
    pub(crate) fn empty_root_probe()->io::Result<()>{
        use std::os::unix::fs::MetadataExt;
        // Mount over /tmp in disposable private namespace; no host files created.
        checked(unsafe{mount(c"tmpfs".as_ptr(),c"/tmp".as_ptr(),c"tmpfs".as_ptr(),2|4|8,c"size=1048576,mode=0700".as_ptr().cast())})?;
        fs::create_dir("/tmp/.old")?;
        fs::write("/tmp/omega-root-marker",b"fixed diagnostic")?;
        let expected=fs::metadata("/tmp")?;
        std::env::set_current_dir("/tmp")?;
        call(unsafe{syscall(155 as c_long,c".".as_ptr(),c".old".as_ptr())})?;
        std::env::set_current_dir("/")?;
        checked(unsafe{umount2(c"/.old".as_ptr(),2)})?;
        fs::remove_dir("/.old")?;
        call(unsafe{syscall(436 as c_long,3u32,u32::MAX,0u32)})?;
        let actual=fs::metadata("/")?;
        if (actual.dev(),actual.ino())!=(expected.dev(),expected.ino())||fs::read("/omega-root-marker")?!=b"fixed diagnostic"||fs::symlink_metadata("/.old").is_ok()||fs::symlink_metadata("/proc").is_ok(){return Err(io::Error::other("empty root switch not confirmed"));}
        println!("EMPTY_ROOT_SWITCH_CONFIRMED: old root detached, no proc mount");
        Ok(())
    }
}
#[cfg(all(target_os="linux",target_arch="x86_64"))]
pub use linux::{fixed_policy_probe,policy_parent};
#[cfg(all(target_os="linux",target_arch="x86_64"))]
pub(crate) use linux::{make_private,drop_bounding,empty_root_probe};
#[cfg(not(all(target_os="linux",target_arch="x86_64")))]
pub fn fixed_policy_probe()->io::Result<ProbeOutcome>{Ok(ProbeOutcome::Unavailable)}
#[cfg(not(all(target_os="linux",target_arch="x86_64")))]
pub fn policy_parent()->io::Result<ProbeOutcome>{Ok(ProbeOutcome::Unavailable)}
#[cfg(all(target_os="linux",not(target_arch="x86_64")))]
pub(crate) fn make_private()->io::Result<()>{Err(io::Error::new(io::ErrorKind::Unsupported,"x86_64 only"))}
#[cfg(all(target_os="linux",not(target_arch="x86_64")))]
pub(crate) fn drop_bounding()->io::Result<()>{Err(io::Error::new(io::ErrorKind::Unsupported,"x86_64 only"))}
#[cfg(all(target_os="linux",not(target_arch="x86_64")))]
pub(crate) fn empty_root_probe()->io::Result<()>{Err(io::Error::new(io::ErrorKind::Unsupported,"x86_64 only"))}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn private_mount(){assert!(private_mountinfo("1 0 0:1 / / rw - tmpfs tmpfs rw"));}
    #[test] fn shared_mount(){assert!(!private_mountinfo("1 0 0:1 / / rw shared:1 - tmpfs tmpfs rw"));}
    #[test] fn slave_mount(){assert!(!private_mountinfo("1 0 0:1 / / rw master:1 - tmpfs tmpfs rw"));}
    #[test] fn malformed_mountinfo(){assert!(!private_mountinfo(""));assert!(!private_mountinfo("broken"));}
    #[test] fn propagation_source(){assert!(!private_mountinfo("1 0 0:1 / / rw propagate_from:2 - tmpfs tmpfs rw"));}
    #[test] fn zero_cap_sets(){assert!(bounding_and_ambient_zero("CapBnd: 0000\nCapAmb: 0000\n"));}
    #[test] fn nonzero_cap_sets(){assert!(!bounding_and_ambient_zero("CapBnd: 1\nCapAmb: 0\n"));}
    #[test] fn missing_or_duplicate_cap_sets(){assert!(!bounding_and_ambient_zero("CapBnd: 0"));assert!(!bounding_and_ambient_zero("CapBnd: 0\nCapBnd: 1\nCapAmb: 0"));}
}
