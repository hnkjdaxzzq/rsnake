use std::collections::VecDeque;
const WIDTH: i32 = 640;
const HEIGHT: i32 = 480;

#[derive(Debug)]
struct Node {
    x_pos: i32,
    y_pos: i32,
}

#[derive(Debug)]
enum SnackPart {
    Head(Node),
    Body(Node),
    Tail(Node),
}

#[derive(Debug)]
enum Direction {
    Up((i32, i32)),
    Down((i32, i32)),
    Left((i32, i32)),
    Right((i32, i32)),
}

#[derive(Debug)]
struct Snack {
    direction: Direction,
    data: VecDeque<SnackPart>,
    head_char: char,
    body_char: char,
    tail_char: char,
    alive: bool,
}

impl Snack {
    fn new() -> Self {
        let head = SnackPart::Head(Node{x_pos: WIDTH/2 + 1, y_pos:HEIGHT/2});
        let body = SnackPart::Body(Node{x_pos: WIDTH/2, y_pos:HEIGHT/2});
        let tail = SnackPart::Tail(Node{x_pos: WIDTH/2 - 1, y_pos:HEIGHT/2});

        let mut vec = VecDeque::new();
        vec.push_back(tail);
        vec.push_back(body);
        vec.push_back(head);

        Self {
            direction: Direction::Right((1,0)),
            data: vec,
            head_char: '@',
            body_char: '*',
            tail_char: 'o',
            alive: true,
        }
    }

    //fn get_head_node(&self) -> Node {
    //    let 
    //}

    fn get_head_forward_node(&self) -> Option<Node> {
        if let Some(SnackPart::Head(head)) = self.data.back() {
            let (dx, dy) = match &self.direction {
                Direction::Up((x, y)) | Direction::Down((x, y)) |
                Direction::Left((x, y)) | Direction::Right((x, y)) => (*x , *y ),
            };
            return Some(Node { x_pos: head.x_pos + dx, y_pos: head.y_pos + dy });
        }
        None
    }

    fn can_eat(&self, food: &Node) -> bool {
        if let Some(head) = self.get_head_forward_node() {
            if head.x_pos == food.x_pos && head.y_pos == food.y_pos {
                return true;
            }
        }
        false
    }

    fn eat_forward(&mut self, food: &Node) {
        if !self.can_eat(food) {
            unreachable!("There is something wrong");
        }
        let Node{x_pos, y_pos} = food; 
        let new_head = SnackPart::Head(Node{x_pos:*x_pos, y_pos:*y_pos});
        if let Some(SnackPart::Head(origin_head)) = self.data.pop_back() {
            let body_node = SnackPart::Body(Node{..origin_head});
            self.data.push_back(body_node);
            self.data.push_back(new_head);

        } else {
            unreachable!("there is something wrong");
        }
    }

    fn forward(&mut self) {
        // 处理老蛇头
        if let Some(new_head) = self.get_head_forward_node() {
            let new_head = SnackPart::Head(Node{..new_head});
            if let Some(SnackPart::Head(origin_head)) = self.data.pop_back() {
                let body_node = SnackPart::Body(Node{..origin_head});
                self.data.push_back(body_node);
                self.data.push_back(new_head);

            } else {
                unreachable!("there is something wrong");
            }
            // 处理老蛇尾
            self.data.pop_front();
            if let Some(SnackPart::Body(new_tail)) = self.data.pop_front() {
                let tail_node = SnackPart::Tail(Node{..new_tail});
                self.data.push_front(tail_node);

            } else {
                unreachable!("there is something wrong");
            }
        } else {
            unreachable!("there is something wrong");
        }

    }

    fn try_forward_is_alived(&mut self) -> bool {
        if let Some(head) = self.get_head_forward_node() {
            let Node{x_pos, y_pos} = head;
            if x_pos <= 0 || x_pos >= WIDTH || y_pos <= 0 || y_pos >= HEIGHT {
                self.alive = false;
                return false;
            }
            for item in self.data.iter().skip(1).take(self.data.len().saturating_sub(2)) {
                let node = match item {
                    SnackPart::Tail(n) | SnackPart::Body(n) => n,
                    _ => unreachable!("there is something wrong!"),
                };
                if x_pos == node.x_pos && y_pos == node.y_pos {
                    self.alive = false;
                    return false;
                }
            }
        }
        true
    }

    fn alive(& self) ->bool {
        self.alive
    }

    fn update(&mut self, food: &Node) {
        if !self.try_forward_is_alived() {
            return;
        }
        if self.can_eat(food) {
            self.eat_forward(food);
        } else {
            self.forward();
        }

    }

    fn change_direction(&mut self, direction: Direction) {
        self.direction = match direction {
            Direction::Up(n) => Direction::Up((0, 1)),
            Direction::Down(n) => Direction::Down((0, -1)),
            Direction::Left(n) => Direction::Left((-1, 0)),
            Direction::Right(n) => Direction::Right((1, 0)),
        }
    }

}

fn main() -> std::io::Result<()> {
    let mut s = Snack::new();
    dbg!(&s);

    s.change_direction(Direction::Right((0,1)));
    s.update(&Node{x_pos: 10, y_pos: 10});
    dbg!(&s);


    s.change_direction(Direction::Up((0,1)));
    s.update(&Node{x_pos: 10, y_pos: 10});
    dbg!(&s);


    s.change_direction(Direction::Left((0,1)));
    s.update(&Node{x_pos: 10, y_pos: 10});
    dbg!(&s);
    Ok(())
}
