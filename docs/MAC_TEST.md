# Testing Jack on a Mac

Thank you for trying this. Jack has never run on a Mac before, so please expect problems. You need a Mac with an Apple chip (M1 or newer), macOS 13 or newer, and about 10 GB of free space. It takes about 20 minutes, plus the download.

## Open it

1. Open the `.dmg` file and drag **Jack** into **Applications**.
2. Open Jack. macOS will block it, because it isn't signed. Go to **System Settings**, **Privacy & Security**, scroll down, and click **Open Anyway**.
3. Choose **Light** and wait for the download.
4. When macOS asks, allow **Microphone** and **Screen Recording**. For dictation, also allow **Accessibility**. Then quit Jack and open it again.

## Try these, and write down what happens

| Try | What should happen |
|---|---|
| Open Finder, press **Control + Option + J**, type "show me how to make a new folder" | An orange pointer lands on something in Finder that makes sense |
| Click where it points | It notices your click and shows the next step |
| Move the Finder window during a step | The pointer moves with it, or hides |
| Press **Control + Option + J** and type "what is a keyframe" | A short answer in a small bar |
| Say "Hey Jack, what is a layer" | It listens, answers, and speaks |
| Hold **Control + Option + D** in Notes and say a sentence | Your words are typed |
| Click the X on the bar | The bar closes |

Please send back: your Mac model, your macOS version, what didn't work, and a photo or screenshot of anything odd. Check that nothing private is on it.

To remove Jack: drag it from Applications to the Bin, and delete the folder `local.jack.assistant` in `~/Library/Application Support`.
