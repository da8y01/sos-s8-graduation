///-------------------------------------------------------------------------------
///
/// This is your calculator implementation task 
/// to practice enums, structs, and methods.
/// 
/// Complete the implementation of the Calculator struct and its methods.
/// 
/// The calculator should support basic arithmetic 
/// operations (addition, subtraction, multiplication)
/// with overflow protection and maintain a history 
/// of operations.
/// 
/// Tasks:
/// 1. Implement the OperationType enum methods
/// 2. Implement the Operation struct constructor
/// 3. Implement all Calculator methods
/// 
///-------------------------------------------------------------------------------

#[derive(Clone)]
pub enum OperationType {
    Addition,
    Subtraction,
    Multiplication
}

impl OperationType {
    // TODO: Return the string representation of the operation sign
    // Addition -> "+", Subtraction -> "-", Multiplication -> "*"
    pub fn get_sign(&self) -> &str {
        // todo!()
        match self {
            OperationType::Addition => "+",
            OperationType::Subtraction => "-",
            OperationType::Multiplication => "*"
        }
    }
    
    // TODO: Perform the operation on two i64 numbers with overflow protection
    // Return Some(result) on success, None on overflow
    //
    // Example: OperationType::Multiplication.perform(x, y)
    pub fn perform(&self, x: i64, y: i64) -> Option<i64> {
        // todo!()
        match self {
            OperationType::Addition => x.checked_add(y),
            OperationType::Subtraction => x.checked_sub(y),
            OperationType::Multiplication => x.checked_mul(y),
        }
    }
}

#[derive(Clone)]
pub struct Operation {
    pub first_num: i64,
    pub second_num: i64,
    pub operation_type: OperationType
}

impl Operation {
    // TODO: Create a new Operation with the given parameters
    pub fn new(first_num: i64, second_num: i64, operation_type: OperationType) -> Self {
        // todo!()
        Self { first_num: first_num, second_num: second_num, operation_type: operation_type }
    }
}

pub struct Calculator {
    pub history: Vec<Operation>
}

impl Calculator {
    // TODO: Create a new Calculator with empty history
    pub fn new() -> Self {
        // todo!()
        Self { history: Vec::new() }
    }
    
    // TODO: Perform addition and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn addition(&mut self, x: i64, y: i64) -> Option<i64> {
        // todo!()
        let op_type = OperationType::Addition;
        let result = op_type.perform(x, y)?;
        let operation = Operation::new(x, y, op_type);
        self.history.push(operation);
        Some(result)
    }
    
    // TODO: Perform subtraction and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn subtraction(&mut self, x: i64, y: i64) -> Option<i64> {
        // todo!()
        let op_type = OperationType::Subtraction;
        let result = op_type.perform(x, y)?;
        let operation = Operation::new(x, y, op_type);
        self.history.push(operation);
        Some(result)
    }
    
    // TODO: Perform multiplication and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn multiplication(&mut self, x: i64, y: i64) -> Option<i64> {
        // todo!()
        let op_type = OperationType::Multiplication;
        let result = op_type.perform(x, y)?;
        let operation = Operation::new(x, y, op_type);
        self.history.push(operation);
        Some(result)
    }
    
    // TODO: Generate a formatted string showing all operations in history
    // Format: "index: first_num operation_sign second_num = result\n"
    //
    // Example: "0: 5 + 3 = 8\n1: 10 - 2 = 8\n"
    pub fn show_history(&self) -> String{
        // todo!()
        if self.history.is_empty() {
            return String::from("");
        }

        let mut history_result = self.history
            .iter()
            .enumerate()
            .map(|(i, op)| {
                let sign = op.operation_type.get_sign();
                let result = op.operation_type.perform(op.first_num, op.second_num);
                match result {
                    Some(res) => format!(
                        "{}: {} {} {} = {}",
                        i,
                        op.first_num,
                        sign,
                        op.second_num,
                        res
                    ),
                    None => format!(
                        "{}: {} {} {} = Overflow",
                        i,
                        op.first_num,
                        sign,
                        op.second_num
                    ),
                }
            })
            .collect::<Vec<String>>()
            .join("\n");
        // history_result.pop();
        history_result.push('\n');
        // println!("the text is: {}", history_result);
        history_result
    }
    
    // TODO: Repeat an operation from history by index
    // Add the repeated operation to history and return the result
    // Return None if the index is invalid
    pub fn repeat(&mut self, operation_index: usize) -> Option<i64>{
        // todo!()
        if operation_index >= self.history.len() {
            return None;
        }

        let op = self.history[operation_index].clone();
        let result = op.operation_type.perform(op.first_num, op.second_num)?;
        self.history.push(op);
        Some(result)
    }
    
    // TODO: Clear all operations from history
    pub fn clear_history(&mut self) {
        // todo!()
        self.history.clear();
    }
}
