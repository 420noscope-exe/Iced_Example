use iced::widget::{button, column, Column};

#[derive(Default)]
struct State{
	num: u8, //the instance's state and data goes here
}

#[derive(Clone)]
enum Message{
	Button, //list event messages for buttons and fields here
}

impl State{
	//this contructor is used for initializing new instances
	fn default() -> State{
		let mut state= State{
			num: 0,
		};
		state
	}
	
	//this function is called when the user interacts with widgets
	fn update(&mut self, message: Message){
		match message{
			Message::Button => self.num = self.num + 1,
			//modify state or run other code
		}
	}
	
	//this function is used to draw the app, it can return any widget Type
	fn view(&self)-> Column<Message> { //in this case we return a column
		let useless_button = button("button")
			.on_press(Message::Button);
			//This message is sent to update every time
			//the button is pressed.
		column![useless_button,]
            .into()
			
	}
	
}

fn main() -> iced::Result{
    iced::application(State::default, State::update, State::view)
        .run()
}