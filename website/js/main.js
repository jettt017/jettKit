
const data=[
['Image Studio','assets/icons/image.svg','Smaller images, same dimensions.','Convert PNG to WebP, resize a photo, or choose how much detail to keep.','03-media','#daf8ed','WebP quality',82,1,100,'%'],
['Video Studio','assets/icons/video.svg','Make it fit.','Set a target size for a video, trim a clip, or pull out the audio track.','03-media','#e4ddff','Target size',25,5,100,' MB'],
['Audio Studio','assets/icons/audio.svg','Fine-tune your sound.','Trim recordings, merge tracks, or convert a WAV file to MP3.','03-media','#ffe4ca','MP3 bitrate',192,64,320,' kbps',32],
['PDF Studio','assets/icons/pdf.svg','Put pages in order.','Rearrange, rotate, or split pages. Export a document as individual images.','04-pdf','#ffe0e9','Export resolution',150,0,2,' DPI'],
['Downloader','assets/icons/download.svg','Save a clip for later.','Preview the available formats and choose a resolution for a permitted download.','02-downloader','#d5efff','Sample resolution',720,0,3,'p']]
let choices=document.querySelector('.choices')
data.forEach(([name,path],i)=>{let b=document.createElement('button');b.innerHTML='<img alt="" src="'+path+'">'+ (matchMedia("(max-width:700px)").matches?['Image','Video','Audio','PDF','Save'][i]:name);b.onclick=()=>show(i);choices.append(b)})
function labels(){Array.from(choices.children).forEach((b,i)=>b.lastChild.textContent=innerWidth<=700?['Image','Video','Audio','PDF','Save'][i]:data[i][0])} addEventListener('resize',labels)
function show(i){
let [name,path,title,desc,file,tint,label,value,min,max,unit,step]=data[i], values=i===3?[72,150,300]:i===4?[360,480,720,1080]:null
Array.from(choices.children).forEach((el,j)=>el.setAttribute('aria-pressed',i===j))
document.querySelector('.panel').style.setProperty('--t',tint)
document.getElementById('art').src='assets/illustrations/'+file+'.webp'
document.getElementById('info').innerHTML='<h3>'+title+'</h3><p>'+desc+'</p><label for="range">'+label+'<strong id="val"></strong></label><input id="range" type="range" min="'+min+'" max="'+max+'" step="'+(step||1)+'" value="'+(values?values.indexOf(value):value)+'"><small>Demo only · '+name+'</small>'
let r=document.querySelector('input');r.oninput=()=>{document.getElementById('val').textContent=(values?values[r.value]:r.value)+unit; r.setAttribute('aria-valuetext',document.getElementById('val').textContent)};r.oninput()
}
show(0)
document.querySelectorAll('.release').forEach(b=>b.onclick=()=>document.querySelector('dialog').showModal())

