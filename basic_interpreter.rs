use std::collections::HashMap;
use std::io::{self, Write};
use std::fs;

#[derive(Debug, Clone)]
enum Token {
    Number(i32),
    Variable(char),
    ArrayAccess(char, Box<Expr>),
    String(String),
    Plus,
    Minus,
    Multiply,
    Divide,
    Modulo,
    LeftParen,
    RightParen,
    Comma,
    Equal,
    NotEqual,
    LessThan,
    GreaterThan,
    LessEqual,
    GreaterEqual,
}

#[derive(Debug, Clone)]
enum Expr {
    Number(i32),
    Variable(char),
    ArrayAccess(char, Box<Expr>),
    String(String),
    BinaryOp(Box<Expr>, char, Box<Expr>),
}

#[derive(Debug, Clone)]
enum Statement {
    Print(Vec<Expr>),
    Let(char, Expr),
    LetArray(char, Expr, Expr),
    Goto(i32),
    If(Expr, char, Expr, i32),
    Dim(char, i32),
    End,
}

struct Interpreter {
    program: HashMap<i32, Statement>,
    variables: HashMap<char, i32>,
    arrays: HashMap<char, Vec<i32>>,
    program_counter: Option<i32>,
    line_numbers: Vec<i32>,
}

impl Interpreter {
    fn new() -> Self {
        let mut variables = HashMap::new();
        for c in 'A'..='Z' {
            variables.insert(c, 0);
        }
        
        Interpreter {
            program: HashMap::new(),
            variables,
            arrays: HashMap::new(),
            program_counter: None,
            line_numbers: Vec::new(),
        }
    }

    fn tokenize(&self, input: &str) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        let mut chars = input.chars().peekable();

        while let Some(&ch) = chars.peek() {
            match ch {
                ' ' | '\t' => {
                    chars.next();
                }
                '0'..='9' => {
                    let mut num = String::new();
                    while let Some(&ch) = chars.peek() {
                        if ch.is_numeric() {
                            num.push(ch);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    tokens.push(Token::Number(num.parse().unwrap()));
                }
                'A'..='Z' => {
                    let var = ch;
                    chars.next();
                    
                    // Check if it's an array access
                    while let Some(&ch) = chars.peek() {
                        if ch == ' ' || ch == '\t' {
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    
                    if let Some(&'(') = chars.peek() {
                        chars.next();
                        let mut depth = 1;
                        let mut expr_str = String::new();
                        
                        while depth > 0 {
                            if let Some(ch) = chars.next() {
                                if ch == '(' {
                                    depth += 1;
                                    expr_str.push(ch);
                                } else if ch == ')' {
                                    depth -= 1;
                                    if depth > 0 {
                                        expr_str.push(ch);
                                    }
                                } else {
                                    expr_str.push(ch);
                                }
                            } else {
                                return Err("Unmatched parenthesis".to_string());
                            }
                        }
                        
                        let index_tokens = self.tokenize(&expr_str)?;
                        let index_expr = self.parse_expression(&index_tokens)?;
                        tokens.push(Token::ArrayAccess(var, Box::new(index_expr)));
                    } else {
                        tokens.push(Token::Variable(var));
                    }
                }
                '"' => {
                    chars.next();
                    let mut string = String::new();
                    while let Some(ch) = chars.next() {
                        if ch == '"' {
                            break;
                        }
                        string.push(ch);
                    }
                    tokens.push(Token::String(string));
                }
                '+' => {
                    tokens.push(Token::Plus);
                    chars.next();
                }
                '-' => {
                    tokens.push(Token::Minus);
                    chars.next();
                }
                '*' => {
                    tokens.push(Token::Multiply);
                    chars.next();
                }
                '/' => {
                    tokens.push(Token::Divide);
                    chars.next();
                }
                '%' => {
                    tokens.push(Token::Modulo);
                    chars.next();
                }
                '(' => {
                    tokens.push(Token::LeftParen);
                    chars.next();
                }
                ')' => {
                    tokens.push(Token::RightParen);
                    chars.next();
                }
                ',' => {
                    tokens.push(Token::Comma);
                    chars.next();
                }
                '=' => {
                    chars.next();
                    tokens.push(Token::Equal);
                }
                '<' => {
                    chars.next();
                    if let Some(&'=') = chars.peek() {
                        chars.next();
                        tokens.push(Token::LessEqual);
                    } else if let Some(&'>') = chars.peek() {
                        chars.next();
                        tokens.push(Token::NotEqual);
                    } else {
                        tokens.push(Token::LessThan);
                    }
                }
                '>' => {
                    chars.next();
                    if let Some(&'=') = chars.peek() {
                        chars.next();
                        tokens.push(Token::GreaterEqual);
                    } else {
                        tokens.push(Token::GreaterThan);
                    }
                }
                _ => {
                    chars.next();
                }
            }
        }

        Ok(tokens)
    }

    fn parse_expression(&self, tokens: &[Token]) -> Result<Expr, String> {
        self.parse_additive(tokens, &mut 0)
    }

    fn parse_additive(&self, tokens: &[Token], pos: &mut usize) -> Result<Expr, String> {
        let mut left = self.parse_multiplicative(tokens, pos)?;

        while *pos < tokens.len() {
            match &tokens[*pos] {
                Token::Plus => {
                    *pos += 1;
                    let right = self.parse_multiplicative(tokens, pos)?;
                    left = Expr::BinaryOp(Box::new(left), '+', Box::new(right));
                }
                Token::Minus => {
                    *pos += 1;
                    let right = self.parse_multiplicative(tokens, pos)?;
                    left = Expr::BinaryOp(Box::new(left), '-', Box::new(right));
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_multiplicative(&self, tokens: &[Token], pos: &mut usize) -> Result<Expr, String> {
        let mut left = self.parse_primary(tokens, pos)?;

        while *pos < tokens.len() {
            match &tokens[*pos] {
                Token::Multiply => {
                    *pos += 1;
                    let right = self.parse_primary(tokens, pos)?;
                    left = Expr::BinaryOp(Box::new(left), '*', Box::new(right));
                }
                Token::Divide => {
                    *pos += 1;
                    let right = self.parse_primary(tokens, pos)?;
                    left = Expr::BinaryOp(Box::new(left), '/', Box::new(right));
                }
                Token::Modulo => {
                    *pos += 1;
                    let right = self.parse_primary(tokens, pos)?;
                    left = Expr::BinaryOp(Box::new(left), '%', Box::new(right));
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_primary(&self, tokens: &[Token], pos: &mut usize) -> Result<Expr, String> {
        if *pos >= tokens.len() {
            return Err("Unexpected end of expression".to_string());
        }

        match &tokens[*pos] {
            Token::Number(n) => {
                *pos += 1;
                Ok(Expr::Number(*n))
            }
            Token::Variable(v) => {
                *pos += 1;
                Ok(Expr::Variable(*v))
            }
            Token::ArrayAccess(v, idx) => {
                *pos += 1;
                Ok(Expr::ArrayAccess(*v, idx.clone()))
            }
            Token::String(s) => {
                *pos += 1;
                Ok(Expr::String(s.clone()))
            }
            Token::LeftParen => {
                *pos += 1;
                let expr = self.parse_additive(tokens, pos)?;
                if *pos >= tokens.len() || !matches!(tokens[*pos], Token::RightParen) {
                    return Err("Expected closing parenthesis".to_string());
                }
                *pos += 1;
                Ok(expr)
            }
            Token::Minus => {
                *pos += 1;
                let expr = self.parse_primary(tokens, pos)?;
                Ok(Expr::BinaryOp(Box::new(Expr::Number(0)), '-', Box::new(expr)))
            }
            _ => Err(format!("Unexpected token: {:?}", tokens[*pos])),
        }
    }

    fn evaluate(&self, expr: &Expr) -> Result<i32, String> {
        match expr {
            Expr::Number(n) => Ok(*n),
            Expr::Variable(v) => Ok(*self.variables.get(v).unwrap_or(&0)),
            Expr::ArrayAccess(v, idx) => {
                let index = self.evaluate(idx)?;
                if let Some(arr) = self.arrays.get(v) {
                    if index >= 0 && (index as usize) < arr.len() {
                        Ok(arr[index as usize])
                    } else {
                        Err(format!("Array index {} out of bounds for array {}", index, v))
                    }
                } else {
                    Err(format!("Array {} not declared", v))
                }
            }
            Expr::String(_) => Err("Cannot evaluate string as number".to_string()),
            Expr::BinaryOp(left, op, right) => {
                let left_val = self.evaluate(left)?;
                let right_val = self.evaluate(right)?;
                match op {
                    '+' => Ok(left_val + right_val),
                    '-' => Ok(left_val - right_val),
                    '*' => Ok(left_val * right_val),
                    '/' => {
                        if right_val == 0 {
                            Err("Division by zero".to_string())
                        } else {
                            Ok(left_val / right_val)
                        }
                    }
                    '%' => {
                        if right_val == 0 {
                            Err("Modulo by zero".to_string())
                        } else {
                            Ok(left_val % right_val)
                        }
                    }
                    _ => Err(format!("Unknown operator: {}", op)),
                }
            }
        }
    }

    fn parse_statement(&self, line: &str) -> Result<(i32, Statement), String> {
        let parts: Vec<&str> = line.trim().split_whitespace().collect();
        if parts.is_empty() {
            return Err("Empty line".to_string());
        }

        let line_num: i32 = parts[0].parse()
            .map_err(|_| "Invalid line number".to_string())?;

        if parts.len() < 2 {
            return Err("No command specified".to_string());
        }

        let command = parts[1];
        let rest = line.split_whitespace().skip(2).collect::<Vec<_>>().join(" ");

        match command {
            "PRINT" => {
                let mut expressions = Vec::new();
                let tokens = self.tokenize(&rest)?;
                let mut pos = 0;
                
                while pos < tokens.len() {
                    let expr = self.parse_primary(&tokens, &mut pos)?;
                    expressions.push(expr);
                    
                    if pos < tokens.len() && matches!(tokens[pos], Token::Comma) {
                        pos += 1;
                    }
                }
                
                Ok((line_num, Statement::Print(expressions)))
            }
            "LET" => {
                let eq_pos = rest.find('=').ok_or("Missing '=' in LET statement")?;
                let var_part = rest[..eq_pos].trim();
                let expr_part = rest[eq_pos + 1..].trim();

                // Check if it's an array assignment
                if var_part.contains('(') {
                    let paren_pos = var_part.find('(').unwrap();
                    let var = var_part.chars().next()
                        .ok_or("Invalid variable name")?;
                    
                    let close_paren = var_part.find(')').ok_or("Missing ')' in array access")?;
                    let index_str = &var_part[paren_pos + 1..close_paren];
                    let index_tokens = self.tokenize(index_str)?;
                    let index_expr = self.parse_expression(&index_tokens)?;
                    
                    let value_tokens = self.tokenize(expr_part)?;
                    let value_expr = self.parse_expression(&value_tokens)?;
                    
                    Ok((line_num, Statement::LetArray(var, index_expr, value_expr)))
                } else {
                    let var = var_part.chars().next()
                        .ok_or("Invalid variable name")?;
                    
                    if !var.is_ascii_uppercase() {
                        return Err("Variable must be A-Z".to_string());
                    }

                    let tokens = self.tokenize(expr_part)?;
                    let expr = self.parse_expression(&tokens)?;
                    Ok((line_num, Statement::Let(var, expr)))
                }
            }
            "GOTO" => {
                let target: i32 = rest.trim().parse()
                    .map_err(|_| "Invalid line number in GOTO")?;
                Ok((line_num, Statement::Goto(target)))
            }
            "IF" => {
                let then_pos = rest.to_uppercase().find("THEN")
                    .ok_or("Missing THEN in IF statement")?;
                let condition = rest[..then_pos].trim();
                let target_str = rest[then_pos + 4..].trim();
                let target: i32 = target_str.parse()
                    .map_err(|_| "Invalid line number after THEN")?;

                // Parse condition
                let comp_ops = ["<=", ">=", "<>", "=", "<", ">"];
                let mut comp_op = ' ';
                let mut comp_pos = None;
                
                for op in &comp_ops {
                    if let Some(pos) = condition.find(op) {
                        comp_pos = Some(pos);
                        comp_op = match *op {
                            "=" => '=',
                            "<>" => '!',
                            "<" => '<',
                            ">" => '>',
                            "<=" => 'L',
                            ">=" => 'G',
                            _ => ' ',
                        };
                        break;
                    }
                }

                let pos = comp_pos.ok_or("Missing comparison operator in IF")?;
                let op_len = match comp_op {
                    'L' | 'G' | '!' => 2,
                    _ => 1,
                };
                
                let left_str = condition[..pos].trim();
                let right_str = condition[pos + op_len..].trim();

                let left_tokens = self.tokenize(left_str)?;
                let left_expr = self.parse_expression(&left_tokens)?;
                
                let right_tokens = self.tokenize(right_str)?;
                let right_expr = self.parse_expression(&right_tokens)?;

                Ok((line_num, Statement::If(left_expr, comp_op, right_expr, target)))
            }
            "DIM" => {
                let paren_pos = rest.find('(').ok_or("Missing '(' in DIM statement")?;
                let var = rest[..paren_pos].trim().chars().next()
                    .ok_or("Invalid array name")?;
                
                if !var.is_ascii_uppercase() {
                    return Err("Array name must be A-Z".to_string());
                }
                
                let close_paren = rest.find(')').ok_or("Missing ')' in DIM statement")?;
                let size_str = &rest[paren_pos + 1..close_paren];
                let size: i32 = size_str.trim().parse()
                    .map_err(|_| "Invalid array size")?;
                
                if size <= 0 {
                    return Err("Array size must be positive".to_string());
                }
                
                Ok((line_num, Statement::Dim(var, size)))
            }
            "END" => Ok((line_num, Statement::End)),
            _ => Err(format!("Unknown command: {}", command)),
        }
    }

    fn add_line(&mut self, line: &str) -> Result<(), String> {
        let (line_num, statement) = self.parse_statement(line)?;
        self.program.insert(line_num, statement);
        
        if !self.line_numbers.contains(&line_num) {
            self.line_numbers.push(line_num);
            self.line_numbers.sort();
        }
        
        Ok(())
    }

    fn execute(&mut self) -> Result<(), String> {
        self.line_numbers.sort();
        
        if self.line_numbers.is_empty() {
            return Err("No program to execute".to_string());
        }

        self.program_counter = Some(0);

        while let Some(pc) = self.program_counter {
            if pc >= self.line_numbers.len() as i32 {
                break;
            }

            let line_num = self.line_numbers[pc as usize];
            let statement = self.program.get(&line_num)
                .ok_or("Internal error: missing line")?
                .clone();

            match statement {
                Statement::Print(expressions) => {
                    for (i, expr) in expressions.iter().enumerate() {
                        match expr {
                            Expr::String(s) => print!("{}", s),
                            _ => {
                                let value = self.evaluate(expr)?;
                                print!("{}", value);
                            }
                        }
                        if i < expressions.len() - 1 {
                            print!(" ");
                        }
                    }
                    println!();
                    self.program_counter = Some(pc + 1);
                }
                Statement::Let(var, expr) => {
                    let value = self.evaluate(&expr)?;
                    self.variables.insert(var, value);
                    self.program_counter = Some(pc + 1);
                }
                Statement::LetArray(var, idx_expr, val_expr) => {
                    let index = self.evaluate(&idx_expr)?;
                    let value = self.evaluate(&val_expr)?;
                    
                    if let Some(arr) = self.arrays.get_mut(&var) {
                        if index >= 0 && (index as usize) < arr.len() {
                            arr[index as usize] = value;
                        } else {
                            return Err(format!("Array index {} out of bounds", index));
                        }
                    } else {
                        return Err(format!("Array {} not declared", var));
                    }
                    self.program_counter = Some(pc + 1);
                }
                Statement::Goto(target) => {
                    let target_idx = self.line_numbers.iter()
                        .position(|&ln| ln == target)
                        .ok_or(format!("Line {} not found", target))?;
                    self.program_counter = Some(target_idx as i32);
                }
                Statement::If(left, op, right, target) => {
                    let left_val = self.evaluate(&left)?;
                    let right_val = self.evaluate(&right)?;
                    
                    let condition = match op {
                        '=' => left_val == right_val,
                        '!' => left_val != right_val,
                        '<' => left_val < right_val,
                        '>' => left_val > right_val,
                        'L' => left_val <= right_val,
                        'G' => left_val >= right_val,
                        _ => false,
                    };

                    if condition {
                        let target_idx = self.line_numbers.iter()
                            .position(|&ln| ln == target)
                            .ok_or(format!("Line {} not found", target))?;
                        self.program_counter = Some(target_idx as i32);
                    } else {
                        self.program_counter = Some(pc + 1);
                    }
                }
                Statement::Dim(var, size) => {
                    let arr = vec![0; size as usize];
                    self.arrays.insert(var, arr);
                    self.program_counter = Some(pc + 1);
                }
                Statement::End => {
                    self.program_counter = None;
                }
            }
        }

        Ok(())
    }

    fn list(&self) {
        for &line_num in &self.line_numbers {
            if let Some(statement) = self.program.get(&line_num) {
                print!("{} ", line_num);
                match statement {
                    Statement::Print(exprs) => {
                        print!("PRINT ");
                        for (i, expr) in exprs.iter().enumerate() {
                            self.print_expr(expr);
                            if i < exprs.len() - 1 {
                                print!(", ");
                            }
                        }
                    }
                    Statement::Let(var, expr) => {
                        print!("LET {} = ", var);
                        self.print_expr(expr);
                    }
                    Statement::LetArray(var, idx, val) => {
                        print!("LET {}(", var);
                        self.print_expr(idx);
                        print!(") = ");
                        self.print_expr(val);
                    }
                    Statement::Goto(target) => print!("GOTO {}", target),
                    Statement::If(left, op, right, target) => {
                        print!("IF ");
                        self.print_expr(left);
                        let op_str = match op {
                            '=' => "=",
                            '!' => "<>",
                            '<' => "<",
                            '>' => ">",
                            'L' => "<=",
                            'G' => ">=",
                            _ => "?",
                        };
                        print!(" {} ", op_str);
                        self.print_expr(right);
                        print!(" THEN {}", target);
                    }
                    Statement::Dim(var, size) => print!("DIM {}({})", var, size),
                    Statement::End => print!("END"),
                }
                println!();
            }
        }
    }

    fn print_expr(&self, expr: &Expr) {
        match expr {
            Expr::Number(n) => print!("{}", n),
            Expr::Variable(v) => print!("{}", v),
            Expr::ArrayAccess(v, idx) => {
                print!("{}(", v);
                self.print_expr(idx);
                print!(")");
            }
            Expr::String(s) => print!("\"{}\"", s),
            Expr::BinaryOp(left, op, right) => {
                print!("(");
                self.print_expr(left);
                print!(" {} ", op);
                self.print_expr(right);
                print!(")");
            }
        }
    }

    fn save(&self, filename: &str) -> Result<(), String> {
        let mut content = String::new();
        for &line_num in &self.line_numbers {
            if let Some(statement) = self.program.get(&line_num) {
                content.push_str(&format!("{} ", line_num));
                match statement {
                    Statement::Print(exprs) => {
                        content.push_str("PRINT ");
                        for (i, expr) in exprs.iter().enumerate() {
                            content.push_str(&self.expr_to_string(expr));
                            if i < exprs.len() - 1 {
                                content.push_str(", ");
                            }
                        }
                    }
                    Statement::Let(var, expr) => {
                        content.push_str(&format!("LET {} = {}", var, self.expr_to_string(expr)));
                    }
                    Statement::LetArray(var, idx, val) => {
                        content.push_str(&format!("LET {}({}) = {}", 
                            var, self.expr_to_string(idx), self.expr_to_string(val)));
                    }
                    Statement::Goto(target) => content.push_str(&format!("GOTO {}", target)),
                    Statement::If(left, op, right, target) => {
                        let op_str = match op {
                            '=' => "=",
                            '!' => "<>",
                            '<' => "<",
                            '>' => ">",
                            'L' => "<=",
                            'G' => ">=",
                            _ => "?",
                        };
                        content.push_str(&format!("IF {} {} {} THEN {}", 
                            self.expr_to_string(left), op_str, self.expr_to_string(right), target));
                    }
                    Statement::Dim(var, size) => content.push_str(&format!("DIM {}({})", var, size)),
                    Statement::End => content.push_str("END"),
                }
                content.push('\n');
            }
        }
        
        fs::write(filename, content)
            .map_err(|e| format!("Error saving file: {}", e))
    }

    fn expr_to_string(&self, expr: &Expr) -> String {
        match expr {
            Expr::Number(n) => n.to_string(),
            Expr::Variable(v) => v.to_string(),
            Expr::ArrayAccess(v, idx) => format!("{}({})", v, self.expr_to_string(idx)),
            Expr::String(s) => format!("\"{}\"", s),
            Expr::BinaryOp(left, op, right) => {
                format!("({} {} {})", self.expr_to_string(left), op, self.expr_to_string(right))
            }
        }
    }

    fn load(&mut self, filename: &str) -> Result<(), String> {
        let content = fs::read_to_string(filename)
            .map_err(|e| format!("Error loading file: {}", e))?;
        
        self.clear();
        
        for line in content.lines() {
            let line = line.trim();
            if !line.is_empty() {
                self.add_line(line)?;
            }
        }
        
        Ok(())
    }

    fn clear(&mut self) {
        self.program.clear();
        self.line_numbers.clear();
        self.variables.clear();
        self.arrays.clear();
        for c in 'A'..='Z' {
            self.variables.insert(c, 0);
        }
    }

    fn run(&mut self) -> Result<(), String> {
        // Reset variables and arrays before running
        for c in 'A'..='Z' {
            self.variables.insert(c, 0);
        }
        self.arrays.clear();
        
        self.execute()
    }
}

fn main() {
    let mut interpreter = Interpreter::new();
    println!("BASIC Interpreter");
    println!("Commands: LIST, RUN, NEW, LOAD <file>, SAVE <file>, QUIT");
    println!("Statements: PRINT, LET, GOTO, IF...THEN, DIM, END");
    println!();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        let parts: Vec<&str> = input.split_whitespace().collect();
        let command = parts[0].to_uppercase();

        match command.as_str() {
            "LIST" => interpreter.list(),
            "RUN" => {
                match interpreter.run() {
                    Ok(_) => {}
                    Err(e) => println!("Error: {}", e),
                }
            }
            "NEW" => {
                interpreter.clear();
                println!("Program cleared");
            }
            "LOAD" => {
                if parts.len() < 2 {
                    println!("Usage: LOAD <filename>");
                } else {
                    match interpreter.load(parts[1]) {
                        Ok(_) => println!("Program loaded"),
                        Err(e) => println!("Error: {}", e),
                    }
                }
            }
            "SAVE" => {
                if parts.len() < 2 {
                    println!("Usage: SAVE <filename>");
                } else {
                    match interpreter.save(parts[1]) {
                        Ok(_) => println!("Program saved"),
                        Err(e) => println!("Error: {}", e),
                    }
                }
            }
            "QUIT" | "EXIT" => {
                println!("Goodbye!");
                break;
            }
            _ => {
                // Try to parse as a program line
                if parts[0].chars().all(|c| c.is_numeric()) {
                    match interpreter.add_line(input) {
                        Ok(_) => {}
                        Err(e) => println!("Error: {}", e),
                    }
                } else {
                    println!("Unknown command: {}", command);
                }
            }
        }
    }
}
