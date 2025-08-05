use std::io;
use rand::Rng;

fn main() {
    println!("Rock, Paper, Scissors!");
    println!("Type 'rock', 'paper', or 'scissors' to play. Type 'quit' to exit.\n");
    
    let choices = ["rock","paper","scissors"];
    let mut player_score = 0;
    let mut computer_score = 0;
    let mut draws = 0;
    
    loop{
		println!("Your move");
		
		let mut input = String::new();
		io::stdin().read_line(&mut input).expect("Failed to read line");
		
		let player = input.trim().to_lowercase();
		
		if player == "quit" {
			println!("Final score: You {} - {} Computer (Draws: {})",player_score,computer_score, draws);
			println!("Thanks for playing");
			break;
		}
		
		let computer = choices[rand::thread_rng().gen_range(0..3)];
		println!("Computer chose: {}",computer);
		
		match (player.as_str(), computer) {
			(a, b) if a == b => {
				println!("It's a draw!\n");
				draws +=1;
			}
			("rock","scissors") | ("paper","rock") | ("scissors", "paper") => {
				println!("You win!\n");
				player_score +=1;	
		}
		_ => {
			println!("Computer wins!\n");
			computer_score +=1;
			
		}
	}
}

}
