struct BrainfuckTape {
    Data: [u8; 30000], // the wiki said 30000 length tape in original, so let's be compliant :D
    CurrPos: usize
}

impl BrainfuckTape {
    // constants, (compile time const, type must be known)
    const MAX_SIZE: usize = 30_000;

    // so this like our constructor over here ig
    fn new() -> Self {
        Self {
            Data: [0; 30000],
            CurrPos: 0
        }
    }

    // guess we gotta give it mut,
    // this means that it can mutate it's instance or sth like it
    fn goLeft(&mut self) -> bool {
        if self.CurrPos <= 0 {
            return false;
        }
        self.CurrPos -= 1;
        true
    }

    fn goRight(&mut self) -> bool {
        if self.CurrPos > (BrainfuckTape::MAX_SIZE - 1) {
            return false;
        }
        self.CurrPos += 1;
        true // not sure why but i guess u do true at end ?
    }

    fn increment(&mut self) -> bool {
        self.Data[self.CurrPos] += 1;
        true
    }

    fn decrement(&mut self) -> bool {
        self.Data[self.CurrPos] -= 1;
        true
    }

    fn isZero(&self) -> bool {
        return self.Data[self.CurrPos] == 0;
    }

    fn printCurrAsChar(&self) {
        print!("{}", self.Data[self.CurrPos] as char);
    }

    fn getInput(&mut self) {
        // scratched, cuz ehhh, dont wanna deal with new line for next one...
        // Array: [type; capacity] = [default, length]
        // let mut buf: [u8; 1] = [0; 1];
        // use std::io::Read;
        // needs that above trait specifier thingy
        // std::io::stdin().read_exact(&mut buf).expect("Invalid input");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read input");

        let buf = input.as_bytes();
        if buf.len() == 0 {
            return
        }
        // WE IGNORE EVERYTHING OTHER THAN THE FIRST THING!!!!!!!
        self.Data[self.CurrPos] = buf[0];
    }

    fn DebugPrint(&mut self) {
        #[cfg(debug_assertions)]
        {
            println!("PointerPos: {ptr}", ptr = self.CurrPos);
            println!("Value at ptr: {value}", value = self.Data[self.CurrPos]);
        }
    }
}

fn main() {
    // this is incorrect, cuz we want mutable
    // let tapersssssssss = BrainfuckTape::new();
    // brace urself, so not optimized....
    let mut tapersssssssss = BrainfuckTape::new();

    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Failed to read input");

    // erm take input as bytes cause the thing we care are bytes, and i think the string are u8 coded?
    let source = input.as_bytes();

    let maxSource = source.len();
    let mut pc = 0;

    // check braces first ig, it's only [ brace so gon be ez, right?
    let mut braceStackTable = Vec::<usize>::new();

    // hashmap of all braces
    use std::collections::HashMap;
    let mut braceMap = HashMap::<usize, usize>::new();
    // brace urself...
    let mut curIdx = 0;
    for &char in source {
        if char == b'[' {
            braceStackTable.push(curIdx);
        }
        if char == b']' {
            let poppedItem = braceStackTable.pop().expect("Free ']' without '['");
            braceMap.insert(poppedItem, curIdx);
            braceMap.insert(curIdx, poppedItem);
        }
        curIdx += 1;
    }
    if !braceStackTable.is_empty()  {
        println!("'[' without matching ']'");
        return;
    }

    loop {

        if tapersssssssss.CurrPos > BrainfuckTape::MAX_SIZE || pc >= maxSource {
            break;
        }
        match source[pc] {
            b'>' => {
                // Move right: Increment the data pointer
                tapersssssssss.goRight();
                tapersssssssss.DebugPrint();
            },
            b'<' => {
                // Move left : Decrement the data pointer
                tapersssssssss.goLeft();
                tapersssssssss.DebugPrint();
            },
            b'+' => {
                // Increment: Increment the curr cell
                tapersssssssss.increment();
                tapersssssssss.DebugPrint();
            },
            b'-' => {
                // Decrement: Decrement the curr cell
                tapersssssssss.decrement();
                tapersssssssss.DebugPrint();
            },
            b'.' => {
                // Output: Output curr cell as char
                tapersssssssss.printCurrAsChar();
                tapersssssssss.DebugPrint();
            },
            b',' => {
                // Input: Read one char into curr cell
                tapersssssssss.getInput();
                tapersssssssss.DebugPrint();
            },
            b'[' => {
                // Loop start: if curr cell be 0, jump past matching ]
                tapersssssssss.DebugPrint();
                if tapersssssssss.isZero() {
                    pc = *braceMap.get(&pc).expect("Erm idk");
                }
            },
            b']' => {
                // Loop end: if curr cell is non-zero, jump back to matching [
                // so we have 2 loop terminating conditions?
                tapersssssssss.DebugPrint();
                if !tapersssssssss.isZero() {
                    pc = *braceMap.get(&pc).expect("Erm idk");
                }
            },
            _ => {
                // ignore these, no one cares abt this cuz why not
            }
        }
        pc += 1;
    }
    println!();
}
