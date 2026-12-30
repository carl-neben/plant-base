import init, { detect } from "/static/detector/detector.js";
await init(); // load the wasm

const video = /** @type {HTMLVideoElement} */ (
  document.querySelector("#camera")
);
const canvas = document.createElement("canvas");
const context = canvas.getContext("2d", { willReadFrequently: true });

function read_one() {
  context?.drawImage(video, 0, 0);
  return context?.getImageData(0, 0, canvas.width - 1, canvas.height - 1); // holds .width, .height, .data
}

async function read() {
  while (true) {
    const frame = read_one();
    if (frame === undefined) {
      continue;
    }

    const code = detect(
      new Uint8Array(frame.data.buffer),
      frame.width,
      frame.height,
    );

    if (code !== undefined) {
      location.href = "/plants/" + encodeURIComponent(code);
      return; // so the camera doesn't keep scanning.
    }

    await new Promise((r) => setTimeout(r, 100)); // re-read every 100 ms
  }
}

async function start() {
  try {
    const stream = await navigator.mediaDevices.getUserMedia({
      video: {
        facingMode: "environment",
      },
    });
    video.srcObject = stream; // set the video object's source to the stream.
    await video.play();
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    await read();
  } catch (e) {
    console.error("error accessing the camera: ", e);
    alert("could not access the camera.");
  }
}

document
  .querySelector("#start_camera")
  ?.addEventListener("click", async (_) => {
    await start();
  });
