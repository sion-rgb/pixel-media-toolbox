import type { Recipe } from "../types";

const step=(action:string,label:string,options:Record<string,string|number|boolean>={})=>({id:crypto.randomUUID(),action,label,options});
export const builtInRecipes:Recipe[]=[
  {id:"website-images",name:"Website Images",description:"Resize → WebP → Compress → Remove Metadata",builtIn:true,steps:[step("image.resize","Resize",{width:1920,height:1080,resizeMode:"long-edge"}),step("image.webp_avif","WebP",{format:"webp",quality:"balanced"}),step("image.compress","Compress",{quality:"balanced"}),step("image.privacy_clean","Remove Metadata",{metadataAction:"removeAll"})]},
  {id:"youtube-upload",name:"YouTube Upload",description:"1080p → MP4 → Balanced",builtIn:true,steps:[step("video.resize","Resize 1080p",{resolution:"1080p",ratio:"16:9",mode:"fit"}),step("video.convert","Convert MP4",{format:"mp4",quality:"high"})]},
  {id:"youtube-shorts",name:"YouTube Shorts",description:"Vertical 1080×1920 → MP4",builtIn:true,steps:[step("video.resize","Vertical 9:16",{resolution:"1080p",ratio:"9:16",mode:"fill"}),step("video.convert","Convert MP4",{format:"mp4",quality:"balanced"})]},
  {id:"instagram-reel",name:"Instagram Reel",description:"Vertical social video",builtIn:true,steps:[step("video.resize","Reel 9:16",{resolution:"1080p",ratio:"9:16",mode:"fill"}),step("video.compress","Social Balance",{quality:"balanced"})]},
  {id:"whatsapp-video",name:"WhatsApp Video",description:"Compatible MP4 with a smaller file",builtIn:true,steps:[step("video.convert","Compatible MP4",{format:"mp4",quality:"small"}),step("video.compress","Small File",{quality:"small"})]},
  {id:"client-delivery",name:"Client Delivery",description:"High-quality MP4 delivery",builtIn:true,steps:[step("video.convert","MP4 Delivery",{format:"mp4",quality:"high"})]},
];
export const recipeActions=["image.resize","image.webp_avif","image.compress","image.privacy_clean","video.compress","video.resize","video.convert","audio.normalize"];
export function loadRecipes():Recipe[]{try{const saved=JSON.parse(localStorage.getItem("pmt-recipes-v1")||"[]") as Recipe[];return [...builtInRecipes,...saved]}catch{return [...builtInRecipes]}}
export function saveRecipes(recipes:Recipe[]){localStorage.setItem("pmt-recipes-v1",JSON.stringify(recipes.filter((recipe)=>!recipe.builtIn)))}
export function recipeOutput(action:string,input:string){const ext=input.split(".").pop()?.toLowerCase()||"bin";switch(action){case"image.webp_avif":return["web","webp"];case"image.resize":return["resized",ext];case"image.compress":return["compressed",ext];case"image.privacy_clean":return["clean",ext];case"video.resize":return["resized","mp4"];case"video.convert":return["mp4","mp4"];case"video.compress":return["compressed","mp4"];case"audio.normalize":return["normalized",ext];default:return["output",ext]}}
