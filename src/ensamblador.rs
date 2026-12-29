use std::collections::BTreeMap;

// Los nombres internos evitan conflictos con registros y palabras reservadas.
#[derive(Default)]
struct Memoria(BTreeMap<String, usize>);

impl Memoria {
    fn operando(&mut self, s: &str) -> Result<String, String> {
        if let Ok(v) = s.parse::<i64>() {
            return Ok(v.to_string());
        }
        if s.starts_with(|c: char| c.is_ascii_digit()) || s.contains('.') {
            return Err(format!("El operando {s} no es un entero de 64 bits."));
        }
        let next = self.0.len();
        let id = self.0.entry(s.into()).or_insert(next);
        Ok(format!("qword ptr [rip + dato_{id}]"))
    }
}

pub fn traducir(codigo: &str, python: bool) -> Result<String, String> {
    let mut mem = Memoria::default();
    let mut asm = String::from(
        ".intel_syntax noprefix\n.text\n.globl main\n.extern printf\nmain:\n    sub rsp, 40\n",
    );
    for (i, linea) in codigo.lines().enumerate() {
        asm.push_str(&format!("    # {linea}\n"));
        let partes = linea.split_whitespace().collect::<Vec<_>>();
        let op = match partes.as_slice() {
            [label] if label.ends_with(':') => label.to_string(),
            ["goto", dest] => format!("jmp {dest}"),
            [cond, v, "goto", dest] => {
                let salto = if *cond == "if" { "jne" } else { "je" };
                format!(
                    "mov rax, {}\n    test rax, rax\n    {salto} {dest}",
                    mem.operando(v)?
                )
            }
            ["print", v] => format!(
                "mov rdx, {}\n    lea rcx, [rip + formato]\n    call printf",
                mem.operando(v)?
            ),
            [dest, "=", args @ ..] => {
                let mut instr = String::new();
                match args {
                    [a] => instr = format!("mov rax, {}", mem.operando(a)?),
                    [un, a] => {
                        instr = format!("mov rax, {}\n    ", mem.operando(a)?);
                        instr.push_str(if *un == "-" {
                            "neg rax"
                        } else {
                            "test rax, rax\n    sete al\n    movzx eax, al"
                        });
                    }
                    [a, sign, b] => {
                        instr.push_str(&format!(
                            "mov rax, {}\n    mov r10, {}\n    ",
                            mem.operando(a)?,
                            mem.operando(b)?
                        ));
                        match *sign {
                        "+"=>instr.push_str("add rax, r10"),
                        "-"=>instr.push_str("sub rax, r10"),
                        "*"=>instr.push_str("imul rax, r10"),
                        "/" if python=>return Err("La división / de Python produce decimales. Usa // si necesitas división entera.".into()),
                        "/"|"//"|"%"=>{
                            instr.push_str("test r10, r10\n    je fallo\n    cqo\n    idiv r10");
                            if python {
                                // Python redondea hacia menos infinito.
                                instr.push_str(&format!("\n    test rdx, rdx\n    je resto_{i}\n    mov r11, rdx\n    xor r11, r10\n    jns resto_{i}\n    dec rax\n    add rdx, r10\nresto_{i}:"));
                            }
                            if *sign=="%"{instr.push_str("\n    mov rax, rdx")}
                        }
                        "and"|"or"=>instr.push_str(&format!("test rax, rax\n    setne al\n    test r10, r10\n    setne r10b\n    {sign} al, r10b\n    movzx eax, al")),
                        _=>{
                            let suf=match *sign{"=="=>"e","!="=>"ne","<"=>"l",">"=>"g","<="=>"le",">="=>"ge",_=>return Err("Operación no admitida".into())};
                            instr.push_str(&format!("cmp rax, r10\n    set{suf} al\n    movzx eax, al"))
                        }
                    }
                    }
                    _ => return Err("Expresión no admitida".into()),
                }
                format!("{instr}\n    mov {}, rax", mem.operando(dest)?)
            }
            _ => return Err(format!("Instrucción no admitida: {linea}")),
        };
        asm.push_str(&format!("    {op}\n"));
    }
    asm.push_str("    xor eax, eax\n    jmp fin\nfallo:\n    mov eax, 1\nfin:\n    add rsp, 40\n    ret\n.data\nformato: .asciz \"%lld\\n\"\n.balign 8\n");
    for (nombre, id) in mem.0 {
        asm.push_str(&format!("dato_{id}: .quad 0    # {nombre}\n"))
    }
    Ok(asm)
}
