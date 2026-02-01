use std::collections::VecDeque;
use std::io::{self, Write};
use std::time::{Duration, Instant};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent},
    execute,
    style::{Color, Print, SetForegroundColor},
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use rand::Rng;

const WIDTH: i32 = 30;
const HEIGHT: i32 = 20;
const FRAME_RATE: u64 = 16;
const SNAKE_SPEED: u64 = 150;

// 屏幕缓冲区
struct ScreenBuffer {
    width: usize,
    height: usize,
    buffer: Vec<Vec<String>>,
    colors: Vec<Vec<Color>>,
}

impl ScreenBuffer {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            buffer: vec![vec!["  ".to_string(); width]; height],
            colors: vec![vec![Color::White; width]; height],
        }
    }

    fn clear(&mut self) {
        for row in &mut self.buffer {
            for cell in row.iter_mut() {
                *cell = "  ".to_string();
            }
        }
        for row in &mut self.colors {
            for color in row.iter_mut() {
                *color = Color::White;
            }
        }
    }

    fn set(&mut self, x: usize, y: usize, s: &str, color: Color) {
        if x < self.width && y < self.height {
            self.buffer[y][x] = s.to_string();
            self.colors[y][x] = color;
        }
    }

    fn render(&self, stdout: &mut io::Stdout) -> io::Result<()> {
        let mut output = String::with_capacity(self.width * self.height * 20);
        
        for (y, row) in self.buffer.iter().enumerate() {
            let mut last_color = Color::Reset;
            for (x, cell) in row.iter().enumerate() {
                let color = self.colors[y][x];
                if color != last_color {
                    output.push_str(&color_to_ansi(color));
                    last_color = color;
                }
                output.push_str(cell);
            }
            output.push_str("\x1b[0m\r\n");
        }
        
        execute!(stdout, MoveTo(0, 0), Print(&output))?;
        Ok(())
    }
}

fn color_to_ansi(color: Color) -> String {
    match color {
        Color::Black => "\x1b[30m".to_string(),
        Color::DarkGrey => "\x1b[90m".to_string(),
        Color::Red => "\x1b[31m".to_string(),
        Color::DarkRed => "\x1b[91m".to_string(),
        Color::Green => "\x1b[32m".to_string(),
        Color::DarkGreen => "\x1b[92m".to_string(),
        Color::Yellow => "\x1b[33m".to_string(),
        Color::DarkYellow => "\x1b[93m".to_string(),
        Color::Blue => "\x1b[34m".to_string(),
        Color::DarkBlue => "\x1b[94m".to_string(),
        Color::Magenta => "\x1b[35m".to_string(),
        Color::DarkMagenta => "\x1b[95m".to_string(),
        Color::Cyan => "\x1b[36m".to_string(),
        Color::DarkCyan => "\x1b[96m".to_string(),
        Color::White => "\x1b[37m".to_string(),
        Color::Grey => "\x1b[97m".to_string(),
        Color::Reset => "\x1b[0m".to_string(),
        _ => "\x1b[37m".to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Node {
    x_pos: i32,
    y_pos: i32,
}

#[derive(Debug)]
enum SnakePart {
    Head(Node),
    Body(Node),
    Tail(Node),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn get_delta(&self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    fn is_opposite(&self, other: &Direction) -> bool {
        matches!(
            (self, other),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Left, Direction::Right)
                | (Direction::Right, Direction::Left)
        )
    }
}

#[derive(Debug)]
struct Snake {
    direction: Direction,
    next_direction: Direction,
    data: VecDeque<SnakePart>,
    alive: bool,
}

impl Snake {
    fn new() -> Self {
        let head = SnakePart::Head(Node { x_pos: WIDTH / 2 + 1, y_pos: HEIGHT / 2 });
        let body = SnakePart::Body(Node { x_pos: WIDTH / 2, y_pos: HEIGHT / 2 });
        let tail = SnakePart::Tail(Node { x_pos: WIDTH / 2 - 1, y_pos: HEIGHT / 2 });

        let mut vec = VecDeque::new();
        vec.push_back(tail);
        vec.push_back(body);
        vec.push_back(head);

        Self {
            direction: Direction::Right,
            next_direction: Direction::Right,
            data: vec,
            alive: true,
        }
    }

    fn get_head_forward_node(&self) -> Option<Node> {
        if let Some(SnakePart::Head(head)) = self.data.back() {
            let (dx, dy) = self.direction.get_delta();
            return Some(Node {
                x_pos: head.x_pos + dx,
                y_pos: head.y_pos + dy,
            });
        }
        None
    }

    fn can_eat(&self, food: &Node) -> bool {
        if let Some(head) = self.get_head_forward_node() {
            return head.x_pos == food.x_pos && head.y_pos == food.y_pos;
        }
        false
    }

    fn eat_forward(&mut self, food: &Node) {
        let new_head = SnakePart::Head(Node { x_pos: food.x_pos, y_pos: food.y_pos });
        if let Some(SnakePart::Head(origin_head)) = self.data.pop_back() {
            self.data.push_back(SnakePart::Body(origin_head));
            self.data.push_back(new_head);
        }
    }

    fn forward(&mut self) {
        if let Some(new_head) = self.get_head_forward_node() {
            if let Some(SnakePart::Head(origin_head)) = self.data.pop_back() {
                self.data.push_back(SnakePart::Body(origin_head));
                self.data.push_back(SnakePart::Head(new_head));
            }
            self.data.pop_front();
            if let Some(SnakePart::Body(new_tail)) = self.data.pop_front() {
                self.data.push_front(SnakePart::Tail(new_tail));
            }
        }
    }

    fn check_collision(&mut self) -> bool {
        if let Some(head) = self.get_head_forward_node() {
            if head.x_pos <= 0 || head.x_pos >= WIDTH - 1 || head.y_pos <= 0 || head.y_pos >= HEIGHT - 1 {
                self.alive = false;
                return true;
            }
            for item in self.data.iter().skip(1).take(self.data.len().saturating_sub(2)) {
                let node = match item {
                    SnakePart::Tail(n) | SnakePart::Body(n) => n,
                    _ => continue,
                };
                if head.x_pos == node.x_pos && head.y_pos == node.y_pos {
                    self.alive = false;
                    return true;
                }
            }
        }
        false
    }

    fn update(&mut self, food: &Node) -> bool {
        if self.check_collision() {
            return false;
        }
        if self.can_eat(food) {
            self.eat_forward(food);
            true
        } else {
            self.forward();
            false
        }
    }

    fn change_direction(&mut self, new_direction: Direction) {
        if !self.direction.is_opposite(&new_direction) {
            self.next_direction = new_direction;
        }
    }

    fn apply_direction(&mut self) {
        self.direction = self.next_direction;
    }

    fn get_all_positions(&self) -> Vec<Node> {
        self.data
            .iter()
            .map(|part| match part {
                SnakePart::Head(n) | SnakePart::Body(n) | SnakePart::Tail(n) => *n,
            })
            .collect()
    }
}

struct Food {
    position: Node,
}

impl Food {
    fn new(snake: &Snake) -> Self {
        Self {
            position: Self::generate_position(snake),
        }
    }

    fn generate_position(snake: &Snake) -> Node {
        let mut rng = rand::thread_rng();
        let snake_positions = snake.get_all_positions();

        loop {
            let x = rng.gen_range(1..WIDTH - 1);
            let y = rng.gen_range(1..HEIGHT - 1);
            let pos = Node { x_pos: x, y_pos: y };

            if !snake_positions.contains(&pos) {
                return pos;
            }
        }
    }

    fn respawn(&mut self, snake: &Snake) {
        self.position = Self::generate_position(snake);
    }
}

struct Game {
    snake: Snake,
    food: Food,
    score: u32,
    last_move_time: Instant,
    screen_buffer: ScreenBuffer,
}

impl Game {
    fn new() -> Self {
        let snake = Snake::new();
        let food = Food::new(&snake);
        Self {
            snake,
            food,
            score: 0,
            last_move_time: Instant::now(),
            screen_buffer: ScreenBuffer::new(WIDTH as usize, HEIGHT as usize + 1),
        }
    }

    fn draw(&mut self) -> io::Result<()> {
        let mut stdout = io::stdout();

        self.screen_buffer.clear();

        // 绘制边框（青色）
        for x in 0..WIDTH as usize {
            self.screen_buffer.set(x, 0, "══", Color::Cyan);
            self.screen_buffer.set(x, (HEIGHT - 1) as usize, "══", Color::Cyan);
        }
        for y in 0..HEIGHT as usize {
            self.screen_buffer.set(0, y, "║ ", Color::Cyan);
            self.screen_buffer.set((WIDTH - 1) as usize, y, " ║", Color::Cyan);
        }
        self.screen_buffer.set(0, 0, "╔═", Color::Cyan);
        self.screen_buffer.set((WIDTH - 1) as usize, 0, "═╗", Color::Cyan);
        self.screen_buffer.set(0, (HEIGHT - 1) as usize, "╚═", Color::Cyan);
        self.screen_buffer.set((WIDTH - 1) as usize, (HEIGHT - 1) as usize, "═╝", Color::Cyan);

        // 绘制食物（红色）
        self.screen_buffer.set(
            self.food.position.x_pos as usize,
            self.food.position.y_pos as usize,
            "<>",
            Color::Red,
        );

        // 绘制蛇
        for part in &self.snake.data {
            let (node, ch, color) = match part {
                SnakePart::Head(n) => (n, "##", Color::Green),
                SnakePart::Body(n) => (n, "[]", Color::Yellow),
                SnakePart::Tail(n) => (n, "()", Color::DarkYellow),
            };
            self.screen_buffer.set(node.x_pos as usize, node.y_pos as usize, ch, color);
        }

        self.screen_buffer.render(&mut stdout)?;
        
        execute!(
            stdout,
            MoveTo(0, HEIGHT as u16),
            Print(format!("分数: {} | Q退出 | 方向键/WASD移动", self.score))
        )?;
        
        stdout.flush()?;
        Ok(())
    }

    fn handle_input(&mut self) -> io::Result<bool> {
        if event::poll(Duration::from_millis(FRAME_RATE))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                match code {
                    KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                        self.snake.change_direction(Direction::Up);
                    }
                    KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                        self.snake.change_direction(Direction::Down);
                    }
                    KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                        self.snake.change_direction(Direction::Left);
                    }
                    KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                        self.snake.change_direction(Direction::Right);
                    }
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                        return Ok(false);
                    }
                    _ => {}
                }
            }
        }
        Ok(true)
    }

    fn update(&mut self) {
        if self.last_move_time.elapsed() >= Duration::from_millis(SNAKE_SPEED) {
            self.snake.apply_direction();
            
            let ate_food = self.snake.update(&self.food.position);
            if ate_food {
                self.score += 10;
                self.food.respawn(&self.snake);
            }
            self.last_move_time = Instant::now();
        }
    }

    fn run(&mut self) -> io::Result<()> {
        let mut stdout = io::stdout();

        terminal::enable_raw_mode()?;
        execute!(stdout, EnterAlternateScreen, Hide)?;

        loop {
            self.draw()?;

            if !self.handle_input()? {
                break;
            }

            self.update();

            if !self.snake.alive {
                execute!(
                    stdout,
                    SetForegroundColor(Color::Red),
                    MoveTo(WIDTH as u16 - 5, (HEIGHT / 2) as u16),
                    Print("游戏结束!"),
                    MoveTo(WIDTH as u16 - 8, (HEIGHT / 2 + 1) as u16),
                    Print(format!("最终分数: {}", self.score)),
                    MoveTo(WIDTH as u16 - 8, (HEIGHT / 2 + 2) as u16),
                    Print("按任意键退出...")
                )?;
                stdout.flush()?;

                loop {
                    if event::poll(Duration::from_millis(100))? {
                        if let Event::Key(_) = event::read()? {
                            break;
                        }
                    }
                }
                break;
            }
        }

        execute!(stdout, Show, LeaveAlternateScreen)?;
        terminal::disable_raw_mode()?;

        println!("感谢游玩！最终分数: {}", self.score);
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let mut game = Game::new();
    game.run()
}
