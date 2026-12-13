use std::collections::HashMap;

#[derive(Debug, Clone)]
pub(crate) enum Value {
    None,
    Bool,
    Int(i64),
    Float(f64),
    Str(String),
    Tuple(Vec<Value>),
    List(Vec<Value>),
    Dict(Vec<(Value, Value)>),
    Global(String),
    Storage { key: String, dtype: String },
    Tensor { key: String, dtype: String, offset: usize, shape: Vec<usize>, stride: Vec<usize> },
    Opaque,
    Mark,
}

impl Value {
    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Dict(items) => items.iter().find(|(k, _)| k.as_str() == Some(key)).map(|(_, v)| v),
            _ => None,
        }
    }

    fn usize_list(&self) -> Option<Vec<usize>> {
        match self {
            Value::Tuple(items) | Value::List(items) => items.iter().map(|v| if let Value::Int(i) = v { usize::try_from(*i).ok() } else { None }).collect(),
            _ => None,
        }
    }
}

const MAX_OPS: usize = 1_000_000;
const MAX_STACK: usize = 100_000;

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], String> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.data.len()).ok_or("the model's pickle ends early")?;
        let s = &self.data[self.at..end];
        self.at = end;
        Ok(s)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn line(&mut self) -> Result<String, String> {
        let rest = &self.data[self.at..];
        let n = rest.iter().position(|c| *c == b'\n').ok_or("the model's pickle has an unfinished name")?;
        let s = std::str::from_utf8(&rest[..n]).map_err(|_| "the model's pickle has a name that is not text")?.to_string();
        self.at += n + 1;
        Ok(s)
    }
}

fn pop(stack: &mut Vec<Value>) -> Result<Value, String> {
    stack.pop().ok_or_else(|| "the model's pickle pops an empty stack".to_string())
}

fn pop_mark(stack: &mut Vec<Value>) -> Result<Vec<Value>, String> {
    let at = stack.iter().rposition(|v| matches!(v, Value::Mark)).ok_or("the model's pickle has no mark")?;
    let items = stack.split_off(at + 1);
    stack.pop();
    Ok(items)
}

fn reduce(callable: Value, args: Value) -> Value {
    let name = match &callable {
        Value::Global(n) => n.as_str(),
        _ => "",
    };
    let items = match args {
        Value::Tuple(items) => items,
        _ => Vec::new(),
    };
    match name {
        "collections OrderedDict" => Value::Dict(Vec::new()),
        "torch._utils _rebuild_tensor_v2" | "torch._utils _rebuild_tensor" => {
            let (Some(Value::Storage { key, dtype }), Some(Value::Int(offset)), Some(shape), Some(stride)) = (items.first(), items.get(1), items.get(2).and_then(Value::usize_list), items.get(3).and_then(Value::usize_list)) else {
                return Value::Opaque;
            };
            Value::Tensor { key: key.clone(), dtype: dtype.clone(), offset: usize::try_from(*offset).unwrap_or(usize::MAX), shape, stride }
        }
        _ => Value::Opaque,
    }
}

pub(crate) fn load(data: &[u8]) -> Result<Value, String> {
    let mut r = Reader { data, at: 0 };
    let mut stack: Vec<Value> = Vec::new();
    let mut memo: HashMap<u32, Value> = HashMap::new();
    for _ in 0..MAX_OPS {
        if stack.len() > MAX_STACK {
            return Err("the model's pickle is too deep".into());
        }
        let op = r.u8()?;
        match op {
            0x80 => {
                r.u8()?;
            }
            b'}' => stack.push(Value::Dict(Vec::new())),
            b']' => stack.push(Value::List(Vec::new())),
            b')' => stack.push(Value::Tuple(Vec::new())),
            b'(' => stack.push(Value::Mark),
            b'N' => stack.push(Value::None),
            0x88 | 0x89 => stack.push(Value::Bool),
            b'K' => stack.push(Value::Int(i64::from(r.u8()?))),
            b'M' => stack.push(Value::Int(i64::from(r.u16()?))),
            b'J' => stack.push(Value::Int(i64::from(r.u32()? as i32))),
            b'G' => {
                let b = r.take(8)?;
                stack.push(Value::Float(f64::from_be_bytes(b.try_into().map_err(|_| "bad float")?)));
            }
            b'X' => {
                let n = r.u32()? as usize;
                let s = std::str::from_utf8(r.take(n)?).map_err(|_| "the model's pickle has text that is not UTF-8")?;
                stack.push(Value::Str(s.to_string()));
            }
            b'c' => {
                let module = r.line()?;
                let name = r.line()?;
                stack.push(Value::Global(format!("{module} {name}")));
            }
            b'q' => {
                let k = u32::from(r.u8()?);
                memo.insert(k, stack.last().cloned().ok_or("memo of an empty stack")?);
            }
            b'r' => {
                let k = r.u32()?;
                memo.insert(k, stack.last().cloned().ok_or("memo of an empty stack")?);
            }
            b'h' => {
                let k = u32::from(r.u8()?);
                stack.push(memo.get(&k).cloned().ok_or("the model's pickle reads a memo it never wrote")?);
            }
            b'j' => {
                let k = r.u32()?;
                stack.push(memo.get(&k).cloned().ok_or("the model's pickle reads a memo it never wrote")?);
            }
            b't' => {
                let items = pop_mark(&mut stack)?;
                stack.push(Value::Tuple(items));
            }
            0x85 => {
                let a = pop(&mut stack)?;
                stack.push(Value::Tuple(vec![a]));
            }
            0x86 => {
                let b = pop(&mut stack)?;
                let a = pop(&mut stack)?;
                stack.push(Value::Tuple(vec![a, b]));
            }
            0x87 => {
                let c = pop(&mut stack)?;
                let b = pop(&mut stack)?;
                let a = pop(&mut stack)?;
                stack.push(Value::Tuple(vec![a, b, c]));
            }
            b'Q' => {
                let pid = pop(&mut stack)?;
                let Value::Tuple(items) = pid else { return Err("the model's pickle has a storage reference that is not a tuple".into()) };
                let dtype = match items.get(1) {
                    Some(Value::Global(g)) => g.rsplit(' ').next().unwrap_or("").to_string(),
                    _ => String::new(),
                };
                let key = items.get(2).and_then(Value::as_str).ok_or("the model's storage reference has no key")?.to_string();
                stack.push(Value::Storage { key, dtype });
            }
            b'R' => {
                let args = pop(&mut stack)?;
                let callable = pop(&mut stack)?;
                stack.push(reduce(callable, args));
            }
            b'b' => {
                pop(&mut stack)?;
            }
            b's' => {
                let v = pop(&mut stack)?;
                let k = pop(&mut stack)?;
                match stack.last_mut() {
                    Some(Value::Dict(items)) => items.push((k, v)),
                    _ => return Err("the model's pickle sets an item on something that is not a dictionary".into()),
                }
            }
            b'u' => {
                let flat = pop_mark(&mut stack)?;
                let Some(Value::Dict(items)) = stack.last_mut() else { return Err("the model's pickle sets items on something that is not a dictionary".into()) };
                let mut it = flat.into_iter();
                while let (Some(k), Some(v)) = (it.next(), it.next()) {
                    items.push((k, v));
                }
            }
            b'a' => {
                let v = pop(&mut stack)?;
                match stack.last_mut() {
                    Some(Value::List(items)) => items.push(v),
                    _ => return Err("the model's pickle appends to something that is not a list".into()),
                }
            }
            b'e' => {
                let more = pop_mark(&mut stack)?;
                match stack.last_mut() {
                    Some(Value::List(items)) => items.extend(more),
                    _ => return Err("the model's pickle appends to something that is not a list".into()),
                }
            }
            b'.' => return pop(&mut stack),
            other => return Err(format!("the model's pickle uses opcode 0x{other:02x}, which formfabric does not read")),
        }
    }
    Err("the model's pickle is too long".into())
}
