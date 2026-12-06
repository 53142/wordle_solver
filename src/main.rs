mod models;
mod wordle_simulator;
mod wordle_solver;
mod wordle_words;

use bevy::{
    input_focus::{
        AutoFocus, tab_navigation::{TabGroup, TabIndex, TabNavigationPlugin},
    }, prelude::*, text::{EditableText, TextCursorStyle}, ui_widgets::TextInput,
};

use crate::{models::WordleLetterResult, wordle_solver::{Guess, WordleSolver}};

#[derive(Component)]
struct GuessInput;

#[derive(Component)]
struct FeedbackInput;

#[derive(Component)]
struct OutputText;

#[derive(Component)]
struct GuessLetterInput(usize);

// Used for storing prev text value to detect changes
#[derive(Component, Default)]
struct PreviousLetterValue(String);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(TabNavigationPlugin)
        .insert_resource(WordleSolver::new())
        .add_systems(Startup, setup)
        .add_systems(Update, submit_guess)
        .run();
}

fn setup(mut commands: Commands) {
    // Create camera for the polayer to see UI
    commands.spawn(Camera2d);
    
    // Main UI container
    let root = commands.spawn(
        Node {
            // Take up full size
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(16),
            ..default()
        }
    ).id();

    // Make title text
    let title = commands.spawn(
        (
            Text::new("Wordle Solver"),
            TextFont {
                font_size: FontSize::Px(40.0),
                ..default()
            },
            TextColor(Color::WHITE)
        )
    ).id();

    // Make text for instructions
    let instructions = commands.spawn(
        Text::new("Enter the guess and the guess results:")
    ).id();

    // Inputs
    let input_container = commands
        .spawn((
            Node {
                width: px(300),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                ..default()
            },
            TabGroup::new(0),
            AutoFocus,
        ))
        .id();

    let guess_label = commands
        .spawn((
            Text::new("Guess"),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ))
        .id();


    let word_input_container = commands.spawn(
    Node {
            width: px(300),
            flex_direction: FlexDirection::Row,
            column_gap: px(8),
            ..default()
        },
    ).id();

    // Render each letter box
    let letter_inputs: Vec<Entity> = (0..5)
        .map(|i| spawn_letter_tile(&mut commands, i))
        .collect();

    // Feedback label
    let feedback_label = commands
        .spawn((
            Text::new("Feedback (G)reen, (Y)ellow, or (B)lack"),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ))
        .id();

    // Feedback input
    let feedback_input = commands.spawn((
        Node {
            width: percent(100),
            border: px(2).all(),
            padding: px(8).all(),
            ..default()
        },
        BorderColor::all(Color::WHITE),
        BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
        TextInput,
        EditableText {
            visible_width: Some(5.0),
            allow_newlines: false,
            ..default()
        },
        TextLayout::no_wrap(),
        TextFont {
            font_size: FontSize::Px(24.0),
            ..default()
        },
        TextCursorStyle::default(),
        TabIndex(1),
        FeedbackInput,
    )).id();

    // Next suggestion output
    let output = commands.spawn(
        (
            Node {
                width: px(350),
                justify_content: JustifyContent::Center,
                padding: px(12).all(),
                ..default()
            },
            Text::new("Next suggestion: SALET"),
            TextFont {
                font_size: FontSize::Px(26.0),
                ..Default::default()
            }
        )
    ).id();

    commands.entity(word_input_container).add_children(&letter_inputs);

    // Put input elements in the input container
    commands.entity(input_container).add_children(&[
        guess_label,
        word_input_container,
        feedback_label,
        feedback_input,
    ]);

    // Put everything in main container
    commands.entity(root).add_children(&[
        title,
        instructions,
        input_container,
        output
    ]);

    let mut wordle_solver = wordle_solver::WordleSolver::new();

    wordle_solver
        .add_guess(Guess::new(
            ['s', 'a', 'l', 'e', 't'],
            [
                WordleLetterResult::IncorrectSpot,
                WordleLetterResult::NotInWord,
                WordleLetterResult::NotInWord,
                WordleLetterResult::IncorrectSpot,
                WordleLetterResult::NotInWord,
            ],
        ))
        .unwrap();
    println!("{:?}", wordle_solver.get_optimal_wordle_word());
}

fn spawn_letter_tile(commands: &mut Commands, index: usize) -> Entity {
    // Outer tile
    let tile = commands.spawn((
        Node {
            width: px(48),
            height: px(48),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: px(2).all(),
            border_radius: BorderRadius::all(
                CornerRadius::circular(px(5.0))
            ),
            ..default()
        },
        BorderColor::all(Color::srgb(0.35, 0.38, 0.42)),
        BackgroundColor(Color::srgb(0.12, 0.13, 0.15)),
    )).id();

    // Inner input
    let input = commands.spawn((
        Node::default(),
        TextInput,
        EditableText {
            visible_width: Some(2.0),
            allow_newlines: false,
            max_characters: Some(1),
            ..default()
        },
        TextFont {
            font_size: FontSize::Px(30.0),
            ..default()
        },
        TextColor(Color::WHITE),
        TextCursorStyle {
            color: Color::WHITE,
            selection_color: Color::srgb(0.2, 0.4, 0.8),
            selected_text_color: Some(Color::WHITE),
            unfocused_selection_color: Color::NONE,
            ..default()
        },
        TextLayout::no_wrap(),
        TabIndex(index as i32),
        // GuessLetterInput(index),
    )).id();

    // Put the text input inside the visual tile.
    commands.entity(tile).add_child(input);

    tile
}

// Check if guess submitted and if so submit guess
fn submit_guess(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut solver: ResMut<WordleSolver>,
    mut guess_inputs: Query<&mut EditableText, (With<GuessInput>, Without<FeedbackInput>)>,
    mut feedback_inputs: Query<&mut EditableText, (With<FeedbackInput>, Without<GuessInput>)>,
    mut output_query: Query<&mut Text, With<OutputText>>,
) {
    // Guess not submitted so return
    if !keyboard.just_pressed(KeyCode::Enter) {
        return;
    }

    // Get the different input fields
    let Ok(mut guess_input) = guess_inputs.single_mut() else {
        return;
    };

    let Ok(mut feedback_input) = feedback_inputs.single_mut() else {
        return;
    };

    let Ok(mut output) = output_query.single_mut() else {
        return;
    };

    // let guess_text = guess_input.value().trim().to_ascii_lowercase();
    // let feedback_text = feedback_input.value().trim().to_ascii_lowercase();

    // finish
}