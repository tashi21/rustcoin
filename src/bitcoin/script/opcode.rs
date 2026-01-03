use {
    super::Command,
    crate::bitcoin::{
        ScriptError,
        script::error::ScriptResult,
        utils::{decode_num, encode_num, hash160, hash256, ripemd160, sha1, sha256},
    },
    num_bigint::BigUint,
};

pub(crate) struct ExecCtx<'z> {
    stack: Vec<Vec<u8>>,
    altstack: Vec<Vec<u8>>,
    cmds: Vec<Command>,
    idx: usize,
    z: &'z BigUint,
}

#[repr(u8)]
#[derive(Debug, Clone)]
pub enum OpCode {
    Op0 = 0x00,
    Op1Neg = 0x4f,
    OpRes,
    Op1,
    Op2,
    Op3,
    Op4,
    Op5,
    Op6,
    Op7,
    Op8,
    Op9,
    Op10,
    Op11,
    Op12,
    Op13,
    Op14,
    Op15,
    Op16,
    OpNop,
    OpVer,
    OpIf,
    OpNotIf,
    OpElse = 0x67,
    OpEndIf,
    OpVerify,
    OpRet,
    OpToAltStack,
    OpFromAltStack,
    Op2Drop,
    Op2Dup,
    Op3Dup,
    Op2Over,
    Op2Rot,
    Op2Swap,
    OpIfDup,
    OpDep,
    OpDrop,
    OpDup,
    OpNip,
    OpOver,
    OpPick,
    OpRoll,
    OpRot,
    OpSwap,
    OpTuck,
    OpSize = 0x82,
    OpEq = 0x87,
    OpEqVerify,
    OpRes1,
    OpRes2,
    Op1Add,
    Op1Sub,
    OpNeg = 0x8f,
    OpAbs,
    OpNot,
    Op0NotEq,
    OpAdd,
    OpSub,
    OpBoolAnd = 0x9a,
    OpBoolOr,
    OpNumEq,
    OpNumEqVerify,
    OpNumNotEq,
    OpLessThan,
    OpGreaterThan,
    OpLessThanOrEq,
    OpGreaterThanOrEq,
    OpMin,
    OpMax,
    OpWithin,
    OpRipemd160,
    OpSha1,
    OpSha256,
    OpHash160,
    OpHash256,
    OpCodeSeparator,
    OpCheckSig,
    OpCheckSigVerify,
    OpCheckMultiSig,
    OpCheckMultiSigVerify,
    OpNop1,
    OpCheckLocktimeVerify,
    OpCheckSequenceVerify,
    OpNop4,
    OpNop5,
    OpNop6,
    OpNop7,
    OpNop8,
    OpNop9,
    OpNop10,
    OpCheckSigAdd,
    OpRet187,
    OpRet188,
    OpRet189,
    OpRet190,
    OpRet191,
    OpRet192,
    OpRet193,
    OpRet194,
    OpRet195,
    OpRet196,
    OpRet197,
    OpRet198,
    OpRet199,
    OpRet200,
    OpRet201,
    OpRet202,
    OpRet203,
    OpRet204,
    OpRet205,
    OpRet206,
    OpRet207,
    OpRet208,
    OpRet209,
    OpRet210,
    OpRet211,
    OpRet212,
    OpRet213,
    OpRet214,
    OpRet215,
    OpRet216,
    OpRet217,
    OpRet218,
    OpRet219,
    OpRet220,
    OpRet221,
    OpRet222,
    OpRet223,
    OpRet224,
    OpRet225,
    OpRet226,
    OpRet227,
    OpRet228,
    OpRet229,
    OpRet230,
    OpRet231,
    OpRet232,
    OpRet233,
    OpRet234,
    OpRet235,
    OpRet236,
    OpRet237,
    OpRet238,
    OpRet239,
    OpRet240,
    OpRet241,
    OpRet242,
    OpRet243,
    OpRet244,
    OpRet245,
    OpRet246,
    OpRet247,
    OpRet248,
    OpRet249,
    OpRet250,
    OpRet251,
    OpRet252,
    OpRet253,
    OpRet254,
    OpInvalidOpCode,
}

impl OpCode {
    pub fn execute(self, ctx: &mut ExecCtx) -> ScriptResult<bool> {
        use OpCode::*;

        match self {
            Op0 => Ok(op_0(ctx)),
            Op1Neg => Ok(op_1negate(ctx)),
            OpRes => Ok(op_return(ctx)),
            Op1 => Ok(op_1(ctx)),
            Op2 => Ok(op_2(ctx)),
            Op3 => Ok(op_3(ctx)),
            Op4 => Ok(op_4(ctx)),
            Op5 => Ok(op_5(ctx)),
            Op6 => Ok(op_6(ctx)),
            Op7 => Ok(op_7(ctx)),
            Op8 => Ok(op_8(ctx)),
            Op9 => Ok(op_9(ctx)),
            Op10 => Ok(op_10(ctx)),
            Op11 => Ok(op_11(ctx)),
            Op12 => Ok(op_12(ctx)),
            Op13 => Ok(op_13(ctx)),
            Op14 => Ok(op_14(ctx)),
            Op15 => Ok(op_15(ctx)),
            Op16 => Ok(op_16(ctx)),
            OpNop | OpNop1 | OpNop4 | OpNop5 | OpNop6 | OpNop7 | OpNop8 | OpNop9 | OpNop10 => {
                Ok(op_nop(ctx))
            }
            OpVer => Ok(op_return(ctx)),
            OpIf => Ok(op_if(ctx)),
            OpNotIf => Ok(op_notif(ctx)),
            OpElse => Err(ScriptError::EvaluationError(
                "OP_ELSE encountered without preceding OP_IF/OP_NOTIF".to_owned(),
            )),
            OpEndIf => Err(ScriptError::EvaluationError(
                "OP_ENDIF encountered without preceding OP_IF/OP_NOTIF".to_owned(),
            )),
            OpVerify => Ok(op_verify(ctx)),
            OpRet | OpRes1 | OpRes2 | OpRet187 | OpRet188 | OpRet189 | OpRet190 | OpRet191
            | OpRet192 | OpRet193 | OpRet194 | OpRet195 | OpRet196 | OpRet197 | OpRet198
            | OpRet199 | OpRet200 | OpRet201 | OpRet202 | OpRet203 | OpRet204 | OpRet205
            | OpRet206 | OpRet207 | OpRet208 | OpRet209 | OpRet210 | OpRet211 | OpRet212
            | OpRet213 | OpRet214 | OpRet215 | OpRet216 | OpRet217 | OpRet218 | OpRet219
            | OpRet220 | OpRet221 | OpRet222 | OpRet223 | OpRet224 | OpRet225 | OpRet226
            | OpRet227 | OpRet228 | OpRet229 | OpRet230 | OpRet231 | OpRet232 | OpRet233
            | OpRet234 | OpRet235 | OpRet236 | OpRet237 | OpRet238 | OpRet239 | OpRet240
            | OpRet241 | OpRet242 | OpRet243 | OpRet244 | OpRet245 | OpRet246 | OpRet247
            | OpRet248 | OpRet249 | OpRet250 | OpRet251 | OpRet252 | OpRet253 | OpRet254
            | OpInvalidCode => Ok(op_return(ctx)),
            OpToAltStack => Ok(op_toaltstack(ctx)),
            OpFromAltStack => Ok(op_fromaltstack(ctx)),
            Op2Drop => Ok(op_2drop(ctx)),
            Op2Dup => Ok(op_2dup(ctx)),
            Op3Dup => Ok(op_3dup(ctx)),
            Op2Over => Ok(op_2over(ctx)),
            Op2Rot => Ok(op_2rot(ctx)),
            Op2Swap => Ok(op_2swap(ctx)),
            OpIfDup => Ok(op_ifdup(ctx)),
            OpDep => Ok(op_depth(ctx)),
            OpDrop => Ok(op_drop(ctx)),
            OpDup => Ok(op_dup(ctx)),
            OpNip => Ok(op_nip(ctx)),
            OpOver => Ok(op_over(ctx)),
            OpPick => Ok(op_pick(ctx)),
            OpRoll => Ok(op_roll(ctx)),
            OpRot => Ok(op_rot(ctx)),
            OpSwap => Ok(op_swap(ctx)),
            OpTuck => Ok(op_tuck(ctx)),
            OpSize => Ok(op_size(ctx)),
            OpEq => Ok(op_equal(ctx)),
            OpEqVerify => Ok(op_equalverify(ctx)),
            Op1Add => Ok(op_1add(ctx)),
            Op1Sub => Ok(op_1sub(ctx)),
            OpNeg => Ok(op_negate(ctx)),
            OpAbs => Ok(op_abs(ctx)),
            OpNot => Ok(op_not(ctx)),
            Op0NotEq => Ok(op_0notequal(ctx)),
            OpAdd => Ok(op_add(ctx)),
            OpSub => Ok(op_sub(ctx)),
            OpBoolAnd => Ok(op_booland(ctx)),
            OpBoolOr => Ok(op_boolor(ctx)),
            OpNumEq => Ok(op_numequal(ctx)),
            OpNumEqVerify => Ok(op_numequalverify(ctx)),
            OpNumNotEq => Ok(op_numnotequal(ctx)),
            OpLessThan => Ok(op_lessthan(ctx)),
            OpGreaterThan => Ok(op_greaterthan(ctx)),
            OpLessThanOrEq => Ok(op_lessthanorequal(ctx)),
            OpGreaterThanOrEq => Ok(op_greaterthanorequal(ctx)),
            OpMin => Ok(op_min(ctx)),
            OpMax => Ok(op_max(ctx)),
            OpWithin => Ok(op_within(ctx)),
            OpRipemd160 => Ok(op_ripemd160(ctx)),
            OpSha1 => Ok(op_sha1(ctx)),
            OpSha256 => Ok(op_sha256(ctx)),
            OpHash160 => Ok(op_hash160(ctx)),
            OpHash256 => Ok(op_hash256(ctx)),
            OpCodeSeparator => todo!(),
            OpCheckSig => todo!(),
            OpCheckSigVerify => todo!(),
            OpCheckMultiSig => todo!(),
            OpCheckMultiSigVerify => todo!(),
            OpCheckLocktimeVerify => todo!(),
            OpCheckSequenceVerify => todo!(),
            OpCheckSigAdd => todo!(),
        }
    }
}

fn op_0(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(0));
    true
}

fn op_1negate(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(-1));
    true
}

fn op_return(_ctx: &mut ExecCtx) -> bool {
    false
}

fn op_1(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(1));
    true
}

fn op_2(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(2));
    true
}

fn op_3(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(3));
    true
}

fn op_4(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(4));
    true
}

fn op_5(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(5));
    true
}

fn op_6(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(6));
    true
}

fn op_7(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(7));
    true
}

fn op_8(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(8));
    true
}

fn op_9(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(9));
    true
}

fn op_10(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(10));
    true
}

fn op_11(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(11));
    true
}

fn op_12(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(12));
    true
}

fn op_13(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(13));
    true
}

fn op_14(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(14));
    true
}

fn op_15(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(15));
    true
}

fn op_16(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(16));
    true
}

fn op_nop(_ctx: &mut ExecCtx) -> bool {
    true
}

fn op_if(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let mut true_items = Vec::new();
        let mut false_items = Vec::new();
        let mut current_items = &mut true_items;
        let mut endifs_needed = 1;
        let mut found = false;
        let mut idx = ctx.idx;

        while idx < ctx.cmds.len() {
            let cmd = &ctx.cmds[idx];
            match cmd {
                Command::OpCode(99) | Command::OpCode(100) => {
                    endifs_needed += 1;
                    current_items.push(cmd.clone());
                }
                Command::OpCode(103) if endifs_needed == 1 => {
                    current_items = &mut false_items;
                }
                Command::OpCode(104) => {
                    if endifs_needed == 1 {
                        found = true;
                        break;
                    }
                    endifs_needed -= 1;
                    current_items.push(cmd.clone());
                }
                _ => current_items.push(cmd.clone()),
            }
            idx += 1;
        }

        if !found {
            false
        } else {
            if decode_num(&ctx.stack.pop().unwrap()) != 0 {
                ctx.cmds.splice(ctx.idx..=idx, true_items);
            } else {
                ctx.cmds.splice(ctx.idx..=idx, false_items);
            }

            true
        }
    }
}

fn op_notif(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let mut true_items = Vec::new();
        let mut false_items = Vec::new();
        let mut current_items = &mut true_items;
        let mut endifs_needed = 1;
        let mut found = false;
        let mut idx = ctx.idx;

        while idx < ctx.cmds.len() {
            let cmd = &ctx.cmds[idx];
            match cmd {
                Command::OpCode(99) | Command::OpCode(100) => {
                    endifs_needed += 1;
                    current_items.push(cmd.clone());
                }
                Command::OpCode(103) if endifs_needed == 1 => {
                    current_items = &mut false_items;
                }
                Command::OpCode(104) => {
                    if endifs_needed == 1 {
                        found = true;
                        break;
                    }
                    endifs_needed -= 1;
                    current_items.push(cmd.clone());
                }
                _ => current_items.push(cmd.clone()),
            }
            idx += 1;
        }

        if !found {
            false
        } else {
            if decode_num(&ctx.stack.pop().unwrap()) == 0 {
                ctx.cmds.splice(ctx.idx..=idx, true_items);
            } else {
                ctx.cmds.splice(ctx.idx..=idx, false_items);
            }

            true
        }
    }
}

fn op_verify(ctx: &mut ExecCtx) -> bool {
    !ctx.stack.is_empty() && decode_num(&ctx.stack.pop().unwrap()) != 0
}

fn op_toaltstack(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        ctx.altstack.push(ctx.stack.pop().unwrap());
        true
    }
}

fn op_fromaltstack(ctx: &mut ExecCtx) -> bool {
    if ctx.altstack.is_empty() {
        false
    } else {
        ctx.stack.push(ctx.altstack.pop().unwrap());
        true
    }
}

fn op_2drop(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        ctx.stack.pop();
        ctx.stack.pop();
        true
    }
}

fn op_2dup(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();

    if len < 2 {
        false
    } else {
        ctx.stack.extend_from_within(len - 2..);
        true
    }
}

fn op_3dup(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();

    if len < 3 {
        false
    } else {
        ctx.stack.extend_from_within(len - 3..);
        true
    }
}

fn op_2over(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();

    if len < 4 {
        false
    } else {
        ctx.stack.extend_from_within(len - 4..len - 2);
        true
    }
}

fn op_2rot(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();

    if len < 6 {
        false
    } else {
        ctx.stack.swap(len - 6, len - 4);
        ctx.stack.swap(len - 5, len - 3);
        ctx.stack.swap(len - 4, len - 2);
        ctx.stack.swap(len - 3, len - 1);
        true
    }
}

fn op_2swap(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();
    if len < 4 {
        false
    } else {
        ctx.stack.swap(len - 2, len - 4);
        ctx.stack.swap(len - 1, len - 3);
        true
    }
}

fn op_ifdup(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let last = ctx.stack.last().unwrap();
        if decode_num(last) != 0 {
            ctx.stack.extend_from_within(ctx.stack.len() - 1..);
        }
        true
    }
}

fn op_depth(ctx: &mut ExecCtx) -> bool {
    ctx.stack.push(encode_num(ctx.stack.len() as i64));
    true
}

fn op_drop(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        ctx.stack.pop();
        true
    }
}

fn op_dup(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();

    if len < 1 {
        false
    } else {
        ctx.stack.extend_from_within(len - 1..);
        true
    }
}

fn op_nip(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();
    if len < 2 {
        false
    } else {
        ctx.stack.swap_remove(len - 2);
        true
    }
}

fn op_over(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();

    if len < 2 {
        false
    } else {
        ctx.stack.extend_from_within(len - 2..len - 1);
        true
    }
}

fn op_pick(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();
    if len < 2 {
        false
    } else {
        let n = decode_num(&ctx.stack.pop().unwrap());
        if n < 0 || n as usize >= len - 1 {
            false
        } else {
            ctx.stack
                .extend_from_within(len - 2 - n as usize..len - 1 - n as usize);
            true
        }
    }
}

fn op_roll(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();
    if len < 2 {
        false
    } else {
        let n = decode_num(&ctx.stack.pop().unwrap());
        if n < 0 || n as usize >= len - 1 {
            false
        } else {
            let item = ctx.stack.remove(len - 2 - n as usize);
            ctx.stack.push(item);
            true
        }
    }
}

fn op_rot(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();

    if len < 3 {
        false
    } else {
        ctx.stack.swap(len - 3, len - 2);
        ctx.stack.swap(len - 2, len - 1);
        true
    }
}

fn op_swap(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();
    if len < 2 {
        false
    } else {
        ctx.stack.swap(len - 2, len - 1);
        true
    }
}

fn op_tuck(ctx: &mut ExecCtx) -> bool {
    let len = ctx.stack.len();
    if len < 2 {
        false
    } else {
        let item = ctx.stack[len - 1].clone();
        ctx.stack.swap(len - 2, len - 1);
        ctx.stack.push(item);
        true
    }
}

fn op_size(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let size = ctx.stack.last().unwrap().len() as i64;
        ctx.stack.push(encode_num(size));
        true
    }
}

fn op_equal(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let b1 = ctx.stack.pop().unwrap();
        let b2 = ctx.stack.pop().unwrap();
        if b1 == b2 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_equalverify(ctx: &mut ExecCtx) -> bool {
    op_equal(ctx) && op_verify(ctx)
}

fn op_1add(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let n = decode_num(&ctx.stack.pop().unwrap());
        ctx.stack.push(encode_num(n + 1));
        true
    }
}

fn op_1sub(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let n = decode_num(&ctx.stack.pop().unwrap());
        ctx.stack.push(encode_num(n - 1));
        true
    }
}

fn op_negate(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let n = decode_num(&ctx.stack.pop().unwrap());
        ctx.stack.push(encode_num(-n));
        true
    }
}

fn op_abs(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let n = decode_num(&ctx.stack.pop().unwrap());
        ctx.stack.push(encode_num(n.abs()));
        true
    }
}

fn op_not(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let n = decode_num(&ctx.stack.pop().unwrap());
        if n == 0 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_0notequal(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let n = decode_num(&ctx.stack.pop().unwrap());
        if n != 0 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_add(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        ctx.stack.push(encode_num(n1 + n2));
        true
    }
}

fn op_sub(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        ctx.stack.push(encode_num(n2 - n1));
        true
    }
}

fn op_booland(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n1 != 0 && n2 != 0 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_boolor(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n1 != 0 || n2 != 0 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_numequal(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n1 == n2 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_numequalverify(ctx: &mut ExecCtx) -> bool {
    op_numequal(ctx) && op_verify(ctx)
}

fn op_numnotequal(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n1 != n2 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_lessthan(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n2 < n1 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_greaterthan(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n2 > n1 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_lessthanorequal(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n2 <= n1 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_greaterthanorequal(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n2 >= n1 {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_min(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n1 <= n2 {
            ctx.stack.push(encode_num(n1));
        } else {
            ctx.stack.push(encode_num(n2));
        }
        true
    }
}

fn op_max(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 2 {
        false
    } else {
        let n1 = decode_num(&ctx.stack.pop().unwrap());
        let n2 = decode_num(&ctx.stack.pop().unwrap());
        if n1 >= n2 {
            ctx.stack.push(encode_num(n1));
        } else {
            ctx.stack.push(encode_num(n2));
        }
        true
    }
}

fn op_within(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.len() < 3 {
        false
    } else {
        let x = decode_num(&ctx.stack.pop().unwrap());
        let min = decode_num(&ctx.stack.pop().unwrap());
        let max = decode_num(&ctx.stack.pop().unwrap());
        if min <= x && x < max {
            ctx.stack.push(encode_num(1));
        } else {
            ctx.stack.push(encode_num(0));
        }
        true
    }
}

fn op_ripemd160(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let data = ctx.stack.pop().unwrap();
        ctx.stack.push(ripemd160(&data).to_vec());
        true
    }
}

fn op_sha1(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let data = ctx.stack.pop().unwrap();
        ctx.stack.push(sha1(&data).to_vec());
        true
    }
}

fn op_sha256(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let data = ctx.stack.pop().unwrap();
        ctx.stack.push(sha256(&data).to_vec());
        true
    }
}

fn op_hash160(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let data = ctx.stack.pop().unwrap();
        ctx.stack.push(hash160(&data).to_vec());
        true
    }
}

fn op_hash256(ctx: &mut ExecCtx) -> bool {
    if ctx.stack.is_empty() {
        false
    } else {
        let data = ctx.stack.pop().unwrap();
        ctx.stack.push(hash256(&data).to_vec());
        true
    }
}
