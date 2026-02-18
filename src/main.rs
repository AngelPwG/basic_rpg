fn main() {
    let mut player = Player{name: String::from("Hero"),health: 100,mana: 50};
    player.execute_move(Move::Attack);
    println!("{:?}", player);
}

#[derive(Debug)]
struct Player{
    name: String,
    health: i32,
    mana: i32
}

enum Move{
    Attack,
    Heal,
    Special,
}

impl Player {
    fn execute_move(&mut self, move_type: Move) {
        match move_type {
            Move::Attack => self.mana -= 10,
            Move::Heal => {
                self.health += 10;
                self.mana -= 5;
            }
            Move::Special => {
                self.health -= 20;
                self.mana -= 30;
            }
        }
    }
}