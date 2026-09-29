mod editline;

use std::cell::RefCell;
use std::env;
use std::io::{Write, stderr};
use std::process::exit;
use std::rc::Rc;

use crate::editline::*;

use librustdbg::{self as rdb, Error, RegisterInfo, Variant, double_to_bytes, to_integral};

fn print_stop_reason(proc: Rc<RefCell<rdb::Process>>, reason: rdb::StopReason) {
    let msg: String;
    match reason.reason {
        rdb::ProcessState::Exited => msg = format!("exited with status {}", reason.info as i32),
        rdb::ProcessState::Terminated => {
            msg = format!("terminated with signal {}", reason.info as i32)
        }
        rdb::ProcessState::Stopped => {
            msg = format!(
                "stopped with signal {} at {:#x}",
                reason.info_string(),
                proc.borrow_mut().get_pc().unwrap().addr()
            );
        }
        librustdbg::ProcessState::Running => todo!(),
    }
    println!("Process {} {}", proc.borrow().pid(), msg);
}

fn split(str: &str, delimiter: char) -> Vec<String> {
    let mut ret: Vec<String> = vec![];
    let mut aux = String::new();
    for c in str.chars() {
        if c == delimiter {
            ret.push(aux);
            aux = String::new();
            continue;
        }
        aux.push(c);
    }
    if aux != delimiter.to_string() {
        ret.push(aux);
    }
    ret
}

fn print_help(args: &Vec<String>) {
    if args.len() == 1 {
        eprintln!(
            "{}\n  {}\n  {}",
            "Available commands:",
            "continue	- Resume the process",
            "register	- Commands for operating on registers"
        );
    } else if "register".starts_with(&args[1]) {
        eprintln!(
            "{}\n  {}\n  {}\n  {}\n  {}",
            "Available commands:",
            "read	- Same as 'read all'",
            "read <register>",
            "read all",
            "write <register> <value>",
        );
    }
}

fn handle_register_read(proc: Rc<RefCell<rdb::Process>>, args: &Vec<String>) {
    if args.len() == 2 || (args.len() == 3 && args[2].contains("all")) {
        for info in rdb::G_REGISTER_INFOS {
            let should_print = (args.len() == 3 || matches!(info.r_type, rdb::RegisterType::GPR))
                && info.name != "orig_rax";
            if !should_print {
                continue;
            }

            // TODO: Handle error
            let regs = proc.borrow_mut().registers.take().unwrap();
            let variant = regs.read(info);
            proc.borrow_mut().registers = Some(regs);
            print!("{}:\t{}\n", info.name, variant.unwrap());
        }
    } else if args.len() == 3 {
        let info = rdb::register_info_by_name(&args[2]).unwrap();
        let regs = proc.borrow_mut().registers.take().unwrap();
        let variant = regs.read(info);
        proc.borrow_mut().registers = Some(regs);
        print!("{}:\t{}\n", info.name, variant.unwrap());
    } else {
        print_help(&vec!["help".to_string(), "register".to_string()]);
    }
}

fn parse_register_value(info: &RegisterInfo, text: &str) -> Result<Variant, Error> {
    if matches!(info.format, rdb::RegisterFormat::UINT) {
        match info.size {
            1 => return Ok(Variant::U8(to_integral::<u8>(text, 16)?)),
            2 => return Ok(Variant::U16(to_integral::<u16>(text, 16)?)),
            4 => return Ok(Variant::U32(to_integral::<u32>(text, 16)?)),
            8 => return Ok(Variant::U64(to_integral::<u64>(text, 16)?)),
            _ => return Err(Error::send("Invalid uint info.size")),
        }
    } else if matches!(info.format, rdb::RegisterFormat::DOUBLEFLOAT) {
        return Ok(Variant::F32(rdb::to_float::<f32>(text)?));
    } else if matches!(info.format, rdb::RegisterFormat::LONGDOUBLE) {
        let v = Variant::Byte128(unsafe { double_to_bytes(rdb::to_float::<f64>(text)?) });
        return Ok(v);
    } else if matches!(info.format, rdb::RegisterFormat::VECTOR) {
        if info.size == 8 {
            return Ok(Variant::Byte64(rdb::parse_vector::<8>(text)?));
        } else if info.size == 16 {
            return Ok(Variant::Byte128(rdb::parse_vector::<16>(text)?));
        }
    }
    Err(Error::send("Invalid format"))
}

fn handle_register_write(proc: Rc<RefCell<rdb::Process>>, args: &Vec<String>) {
    if args.len() != 4 {
        print_help(&vec!["help".to_string(), "register".to_string()]);
    } else {
        let info = rdb::register_info_by_name(&args[2]).unwrap();
        let value = parse_register_value(info, &args[3]).unwrap();
        let mut regs = proc.borrow_mut().registers.take().unwrap();
        regs.write(info, value).unwrap();
        proc.borrow_mut().registers = Some(regs);
    }
}

fn handle_register_command(proc: Rc<RefCell<rdb::Process>>, args: &Vec<String>) {
    if args.len() < 2 {
        print_help(&vec!["help".to_string(), "register".to_string()]);
        return;
    }
    if "read".starts_with(&args[1]) {
        handle_register_read(proc.clone(), args);
    } else if "write".starts_with(&args[1]) {
        handle_register_write(proc.clone(), args);
    } else {
        print_help(&vec!["help".to_string(), "register".to_string()]);
    }
}

fn handle_command(proc: Rc<RefCell<rdb::Process>>, line: &str) {
    let args = split(line, ' ');
    let command = &args[0];
    if "continue".starts_with(command) {
        // TODO: remove unwrap and deal with error
        proc.borrow_mut().resume().unwrap();
        let reason = proc.borrow_mut().wait_on_signal().unwrap();
        print_stop_reason(proc.clone(), reason);
    } else if "help".starts_with(command) {
        print_help(&args);
    } else if "register".starts_with(command) {
        handle_register_command(proc.clone(), &args);
    } else {
        eprintln!("Unknown command");
    }
}

fn main_loop(proc: Rc<RefCell<rdb::Process>>) {
    loop {
        let line = readline("(rdb) ").unwrap();
        let mut line_str = String::new();

        if line == "" {
            if let Some(last_line) = history_list().last() {
                line_str = last_line.clone();
            }
        } else {
            line_str = line;
            add_history(&line_str);
        }

        if !line_str.is_empty() {
            // TODO: handle error
            handle_command(proc.clone(), &line_str);
        }
    }
}

fn attach(args: &Vec<String>) -> Result<Rc<RefCell<rdb::Process>>, rdb::Error> {
    if args.len() == 3 && args[1] == "-p" {
        match args[2].parse::<i32>() {
            Ok(pid) => return rdb::Process::attach(pid),
            Err(_) => return Err(rdb::Error::send("Pid must be a number")),
        };
    }
    rdb::Process::launch(String::from(&args[1]), true, None)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        stderr()
            .write_all("No arguments given\n".as_bytes())
            .unwrap();
        exit(-1);
    }

    main_loop(attach(&args).unwrap());
}
