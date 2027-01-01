// the size of the pictures kept by admin-server
const SIDE = 256

// makes a 256x256 PNG from the chosen file, so a 5 MB photo is not sent for nothing.
// this is for speed only: admin-server does its own checks.
// throws if the browser cannot read the file as a picture
export async function shrinkImage(file: File): Promise<Blob> {
  const picture = await createImageBitmap(file)

  const canvas = document.createElement('canvas')
  canvas.width = SIDE
  canvas.height = SIDE
  const context = canvas.getContext('2d')!
  context.imageSmoothingQuality = 'high'

  // the biggest square in the middle of the picture: the rest is cut, nothing is stretched
  const square = Math.min(picture.width, picture.height)
  const left = (picture.width - square) / 2
  const top = (picture.height - square) / 2
  context.drawImage(picture, left, top, square, square, 0, 0, SIDE, SIDE)

  return new Promise((resolve, reject) => {
    canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error('no picture'))), 'image/png')
  })
}
