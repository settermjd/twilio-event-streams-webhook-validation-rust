<!-- markdownlint-disable MD013 -->

# Event Streams Webhook Validation Rust Demo

This repository demonstrates how to validate both GET and POST event streams webhook requests from Twilio in Rust.

## Prerequisites

To run the app locally, you need the following:

- Rust (1.85 or above) and Cargo (1.94 or above).
  [Follow the installation instructions](https://doc.rust-lang.org/cargo/getting-started/installation.html) if you haven't installed them yet.
- An [ngrok][ngrok] account
- A [Twilio account][twilio_signup]

## Quickstart

1. Clone or download this repository
1. In your terminal have ngrok create a secure tunnel between the public internet and the application on port 3000

   ```bash
   ngrok http 3000
   ```

1. Start the application

   ```bash
   cargo run
   ```

1. Copy `.env.example` as `.env`
1. Register the required environment variables.
   To set them:
   - Copy the Forwarding URL from ngrok's terminal output, and set it as the value of `EXTERNAL_URL`.
   - Go to the [Twilio Console][twilio_console] and find your **Auth Token** in the Workbench at the bottom of the main dashboard.
     Copy and paste it into `.env` as the value of `TWILIO_AUTH_TOKEN`.
   - Save the changes to _.env_.

## Test that the application works as expected

Before you can do that, you have to create two sink resources.
This is because they're a quick and easy way to simulate sending webhook requests to the application so that it can validate them.
To create them:

- In [the Twilio Console][twilio_console], navigate through **Explore Products > Developer Tools >** [Event Streams][twilio_event_streams].
- Then, click **Create new sink** to start the process.
  ![](./docs/images/manage-sinks-and-subscriptions.png)
- Set **Sink description** to "Validate Webhook Sink".
- Set **sink type** to "Webhook".
  ![](./docs/images/create-new-sink-step-one.png)
- Click **Next step**.
- Set Destination to the **Forwarding** URL printed by ngrok, with "/webhook" at the end
- Leave **Method** set to "POST"
- Click **Finish**
  ![](./docs/images/create-new-sink-step-two.png)
- With the POST webhook sink created, repeat the process.
  However, this time, set **Method** to "GET" instead of "POST" and give the webhook sink a name that indicates that it's for GET requests.

With the sinks created, open the webhook sink for testing POST requests, and scroll to the bottom of the page where you'll see the Test sink section.
There, click **Send test event** to send a test POST webhook event request to the application.

Now, switch to the terminal tab where ngrok is running.
There, in the ngrok terminal output, you'll see that the request was received.
Then, switch to the terminal tab where the Rust application's running.
You should see "Request was VALID" written to the terminal output, similar to the example output below.

Now, send a test event from the GET webhook sink and see if "Request was VALID" was printed to the terminal's output.

## Contributing

If you want to contribute to the project, whether you have found issues with it or just want to improve it, here's how:

[Issues][project_issues]: ask questions and submit your feature requests, bug reports, etc
[Pull requests][project_prs]: send your improvements

## License

[MIT][mit_license]

## Disclaimer

No warranty expressed or implied. Software is as is.

[mit_license]: http://www.opensource.org/licenses/mit-license.html
[ngrok]: https://ngrok.com/
[project_issues]: https://github.com/settermjd/rustlio/issues
[project_prs]: https://github.com/settermjd/rustlio/pulls
[twilio_console]: https://console.twilio.com
[twilio_event_streams]: https://console.twilio.com/us1/develop/event-streams/sinks
[twilio_signup]: https://www.twilio.com/try-twilio

<!-- markdownlint-enable MD013 -->
