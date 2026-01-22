use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::Shell;
use openmatic::codec::ProgmaticProfile;
use openmatic::codec::decode::decode_progmatic_profile;
use openmatic::codec::encode::encode_progmatic_profile;
use openmatic::datetime::DateTime;
use openmatic::datetime::WEEKDAYS;
use openmatic::openmatic::OpenmaticProfile;
use openmatic::progmatic::{ProgmaticDevice, device::PROGMATIC_PROFILE_DATA_LENGTH};
use std::fs::File;
use std::io;
use std::io::{Read, Write};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Summarize a PROGmatic profile (either from PROGmatic or from a file)
    Info {
        /// Path to input file (if not specified it will read from PROGmatic)
        #[arg(long)]
        file: Option<String>,
        /// Show heating schedule per weekday
        #[arg(long)]
        show_schedule: bool,
        /// Show vacations
        #[arg(long)]
        show_vacations: bool,
    },
    /// Dump a PROGmatic profile from the device to a file
    Dump {
        /// Path to output file
        output: String,
        /// Check received data by parsing it before saving it to the file
        #[arg(long)]
        check: bool,
        /// Allows overwriting existing output files
        #[arg(long, short)]
        force: bool,
    },
    /// Flash a PROGmatic profile from a file to the device
    Flash {
        /// Path to input file
        file: String,
        /// Update the timestamp to the current system time before flashing it to PROGmatic
        #[arg(long)]
        update_timestamp: bool,
        /// Check data in the file by parsing it before flashing it to the PROGmatic device
        #[arg(long)]
        check: bool,
        /// Verify the data after flashing by dumping it from PROGmatic and comparing it to the original data
        #[arg(long)]
        verify: bool,
    },
    /// Import an OPENmatic file and save it as a PROGmatic file
    Import {
        /// Path to OPENmatic input file
        input: String,
        /// Path to PROGmatic output file
        output: String,
        /// Allows overwriting existing output files
        #[arg(long, short)]
        force: bool,
    },
    /// Export a PROGmatic file and save it as an OPENmatic file
    Export {
        /// Path to PROGmatic input file
        input: String,
        /// Path to OPENmatic output file
        output: String,
        /// Allows overwriting existing output files
        #[arg(long, short)]
        force: bool,
    },
    /// Generate shell completions
    Completions { shell: Shell },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Info {
            file,
            show_schedule,
            show_vacations,
        } => {
            let progmatic_profile = if let Some(file) = file {
                let mut file = File::open(file).expect("Failed to open file");
                decode_progmatic_profile(&mut file).expect("Failed to decode data from file")
            } else {
                let progmatic =
                    ProgmaticDevice::open().expect("Failed to initialize PROGmatic device");
                println!("Connected to PROGmatic.\nReading profile data...");
                let progmatic_profile_data = progmatic
                    .read_profile_data()
                    .expect("Failed to read data from PROGmatic device");
                decode_progmatic_profile(&mut &progmatic_profile_data[..])
                    .expect("Failed to decode data received from PROGmatic")
            };

            let timestamp = progmatic_profile.datetime;
            println!(
                "Timestamp: {:02}:{:02} {:02}.{:02}.{}",
                timestamp.hour(),
                timestamp.minute(),
                timestamp.day(),
                timestamp.month(),
                timestamp.year()
            );
            println!("Revision: {}", progmatic_profile.revision);
            println!(
                "Rooms ({}):",
                progmatic_profile
                    .rooms
                    .iter()
                    .filter(|room| room.is_some())
                    .count()
            );

            for (i, room) in progmatic_profile.rooms.iter().enumerate() {
                if let Some(room) = room {
                    println!("  P{:02}:", i + 1,);
                    println!("    Name: {}", room.name);
                    if room.settings.child_lock {
                        println!("    Child lock: enabled");
                    } else {
                        println!("    Child lock: disabled");
                    }
                    println!(
                        "    Temperatures: {}°C / {}°C",
                        room.settings.temperature_low, room.settings.temperature_high
                    );
                    println!(
                        "    Offset Temperature: {}°C",
                        room.settings.temperature_offset
                    );
                    if show_schedule {
                        println!("    Schedule:");
                        for weekday in WEEKDAYS {
                            let time_intervals = room.settings.time_intervals_per_day
                                [*weekday as usize]
                                .iter()
                                .filter_map(|time_interval| time_interval.as_ref())
                                .map(|time_interval| {
                                    format!("{} - {}", time_interval.start(), time_interval.end())
                                })
                                .collect::<Vec<String>>()
                                .join(", ");
                            println!("      {:?}: {}", weekday, time_intervals);
                        }
                    }
                    let vacation_count = room
                        .settings
                        .vacations
                        .iter()
                        .filter(|vacation| vacation.is_some())
                        .count();

                    if show_vacations && vacation_count > 0 {
                        println!("    Vacations ({}):", vacation_count);
                        for vacation in room.settings.vacations.iter().flatten() {
                            println!(
                                "      - {} - {}: {}°C",
                                vacation.start, vacation.end, vacation.temperature
                            );
                        }
                    } else {
                        println!("    Vacations: {}", vacation_count);
                    }
                }
            }
        }
        Command::Dump {
            output,
            check,
            force,
        } => {
            let progmatic = ProgmaticDevice::open().expect("Failed to initialize PROGmatic device");

            let mut file_options = File::options();
            if force {
                file_options.create(true).truncate(true).write(true);
            } else {
                file_options.create_new(true).write(true);
            }
            let mut file = file_options
                .open(&output)
                .expect("Failed to create/open file");

            println!("Reading...");

            let progmatic_profile_data = progmatic
                .read_profile_data()
                .expect("Failed to read profile data from PROGmatic device");

            if check {
                if let Err(err) = decode_progmatic_profile(&mut &progmatic_profile_data[..]) {
                    eprintln!("ERROR: {err}");
                    eprintln!("Failed to parse data received from PROGmatic");
                    return;
                } else {
                    println!("Successfully parsed data received from PROGmatic");
                }
            }

            file.write_all(&progmatic_profile_data)
                .expect("Failed to write dumped data to file");

            println!("Successfully dumped profile data to {output}");
        }
        Command::Flash {
            file,
            update_timestamp,
            check,
            verify,
        } => {
            let mut file = File::open(file).expect("Failed to open file");

            let mut progmatic_profile_data = [0u8; PROGMATIC_PROFILE_DATA_LENGTH];
            file.read_exact(&mut progmatic_profile_data)
                .expect("Failed to read profile data from file");

            if check {
                if let Err(err) = decode_progmatic_profile(&mut &progmatic_profile_data[..]) {
                    eprintln!("ERROR: {err}");
                    eprintln!("Failed to parse profile data from file");
                    return;
                } else {
                    println!("Successfully parsed profile data from file");
                }
            }

            if update_timestamp {
                let current_datetime =
                    DateTime::now().expect("Failed to get current data and time");
                println!("Update timestamp to {}", current_datetime);
                progmatic_profile_data[34..39].copy_from_slice(&[
                    current_datetime.minute(),
                    current_datetime.hour(),
                    current_datetime.day(),
                    current_datetime.month(),
                    (current_datetime.year() - 2000) as u8,
                ]);
            }

            let progmatic = ProgmaticDevice::open().expect("Failed to initialize PROGmatic device");

            println!("Connected to PROGmatic.\nWriting profile data...");
            progmatic
                .write_profile_data(&progmatic_profile_data)
                .expect("Failed to write profile data to PROGmatic");
            println!("Successfully flashed to PROGmatic");

            if verify {
                println!("Verifying...");
                let progmatic_profile_data_read = progmatic
                    .read_profile_data()
                    .expect("Failed to read profile data from PROGmatic to verify it");

                if progmatic_profile_data_read == progmatic_profile_data {
                    println!("Verification successful.");
                } else {
                    eprintln!("Verification failed.");
                }
            }
        }
        Command::Import {
            input,
            output,
            force,
        } => {
            let openmatic_profile: OpenmaticProfile = if input == "-" {
                serde_json::from_reader(&io::stdin()).expect("Failed to parse OPENmatic profile")
            } else {
                let file = File::open(input).expect("Failed to open OPENmatic file");
                serde_json::from_reader(&file).expect("Failed to parse OPENmatic profile")
            };
            let progmatic_profile: ProgmaticProfile = openmatic_profile
                .try_into()
                .expect("Failed to import OPENmatic profile as PROGmatic profile");

            let mut file_options = File::options();
            if force {
                file_options.create(true).truncate(true).write(true);
            } else {
                file_options.create_new(true).write(true);
            }
            let mut file = file_options
                .open(output)
                .expect("Failed to create/open PROGmatic file");

            encode_progmatic_profile(&mut file, &progmatic_profile)
                .expect("Failed to encode PROGmatic profile to file");

            println!("Successfully imported OPENmatic profile to PROGmatic profile");
        }
        Command::Export {
            input,
            output,
            force,
        } => {
            let file = File::open(input).expect("Failed to open PROGmatic file");
            let progmatic_profile =
                decode_progmatic_profile(&file).expect("Failed to parse PROGmatic profile");
            let openmatic_profile: OpenmaticProfile = progmatic_profile.into();

            if output == "-" {
                serde_json::to_writer_pretty(&io::stdout(), &openmatic_profile)
                    .expect("Failed to serialize OPENmatic profile to stdout");
                return;
            }

            let mut file_options = File::options();
            if force {
                file_options.create(true).truncate(true).write(true);
            } else {
                file_options.create_new(true).write(true);
            }
            let mut file = file_options
                .open(output)
                .expect("Failed to create/open OPENmatic file");

            serde_json::to_writer_pretty(&mut file, &openmatic_profile)
                .expect("Failed serialize OPENmatic profile to file");

            println!("Successfully exported PROGmatic profile to OPENmatic profile");
        }
        Command::Completions { shell } => {
            let command = &mut Cli::command();
            clap_complete::generate(
                shell,
                command,
                command.get_name().to_string(),
                &mut io::stdout(),
            );
        }
    }
}
