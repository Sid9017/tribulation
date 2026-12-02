(() => {
  'use strict';
  const data = window.CHARACTER_DESIGN;
  const root = document.documentElement;
  const sexes = [{id:'male',label:'男版'},{id:'female',label:'女版'}];
  const label = {male:'男版',female:'女版',large:'大立绘',small:'小 Sprite'};
  const esc = s => String(s).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
  const file = (c,sex,size) => `assets/${c.id}-${sex}-${size === 'large' ? 'portrait' : 'sprite'}.png`;
  const assetButton = (c,sex,size,cls='art') => `<button class="${cls}" data-open="${c.id}:${sex}:${size}" aria-label="查看${c.name}${label[sex]}${label[size]}"><img src="${file(c,sex,size)}" alt="${c.name}${label[sex]}${label[size]}" draggable="false"></button>`;
  const cards = document.getElementById('classes');
  if(cards) cards.innerHTML = data.classes.map((c,index) => `<section class="sect-card" aria-labelledby="sect-${c.id}"><div class="sect-header"><span class="sect-number">0${index+1}</span><h2 class="sect-name" id="sect-${c.id}">${c.name}<span class="sect-english">${c.english}</span></h2><span class="sect-role">${c.role}</span></div><div class="large-pair">${sexes.map(s=>`<figure class="figure" data-sex="${s.id}">${assetButton(c,s.id,'large')}<figcaption>${s.label} · ${c.poses[s.id]}</figcaption></figure>`).join('')}</div><div class="sprite-section"><div class="sprite-section-title"><span>小 SPRITE</span><span>正常比例 · 俯视镜头</span></div><div class="sprite-pair">${sexes.map(s=>`<button class="sprite-choice" data-sex="${s.id}" data-open="${c.id}:${s.id}:small" aria-label="查看${c.name}${s.label}小 Sprite"><img src="${file(c,s.id,'small')}" alt="${c.name}${s.label}小 Sprite"><span>${s.label}</span></button>`).join('')}</div></div><div class="traits"><p class="trait-summary">${c.shape} · ${c.summary}</p><div class="palette">${c.palette.map(p=>`<i style="background:${p}" aria-hidden="true"></i>`).join('')}<span>${c.colors}</span></div></div></section>`).join('');
  const stage = document.getElementById('screen-characters');
  if(stage) stage.innerHTML = sexes.flatMap(s=>data.classes.map(c=>`<figure class="screen-person" data-screen-sex="${s.id}"><img src="${file(c,s.id,'small')}" alt="${c.name}${s.label}小尺寸"><figcaption>${c.name} · ${s.label}</figcaption></figure>`)).join('');
  const contact = document.getElementById('contact-rows');
  if(contact) contact.innerHTML = data.classes.map(c=>`<section class="contact-row"><h2>${c.name}<span class="sect-english">${c.english} · ${c.role}</span></h2><div class="contact-art">${['male','female'].flatMap(sex=>['large','small'].map(size=>`<figure>${assetButton(c,sex,size,'contact-open')}<figcaption>${label[sex]} · ${label[size]}</figcaption></figure>`)).join('')}</div></section>`).join('');
  document.querySelectorAll('[data-gender-choice],[data-view-choice],[data-background-choice]').forEach(button=>button.addEventListener('click',()=>{
    const kind=['gender','view','background'].find(k=>button.hasAttribute(`data-${k}-choice`));
    document.body.dataset[kind]=button.getAttribute(`data-${kind}-choice`);
    document.querySelectorAll(`[data-${kind}-choice]`).forEach(b=>{const on=b===button;b.classList.toggle('selected',on);b.setAttribute('aria-pressed',String(on));});
  }));
  const range=document.getElementById('sprite-size');
  if(range) range.addEventListener('input',()=>{root.style.setProperty('--sprite-size',`${range.value}px`);document.getElementById('sprite-size-value').textContent=`${range.value} px`;document.getElementById('screen-size').textContent=`${range.value} PX`;});
  const silhouette=document.getElementById('silhouette-toggle');
  if(silhouette) silhouette.addEventListener('change',()=>document.querySelector('.game-screen').classList.toggle('silhouette',silhouette.checked));
  const fit=document.querySelector('.screen-fit');
  if(fit){const resize=()=>document.querySelector('.game-screen').style.transform=`scale(${fit.clientWidth/480})`;new ResizeObserver(resize).observe(fit);resize();}
  const box=document.getElementById('lightbox');
  let selected=null;
  function openAsset(key){const[id,sex,size]=key.split(':');const c=data.classes.find(c=>c.id===id);if(!c)return;selected={c,sex,size};document.getElementById('lightbox-title').textContent=`${c.name} · ${label[sex]} · ${label[size]}`;document.getElementById('lightbox-subtitle').textContent=`${c.role} / ${c.shape}`;const img=document.getElementById('lightbox-image');img.src=file(c,sex,size);img.alt=`${c.name}${label[sex]}${label[size]}`;const link=document.getElementById('download-original');link.href=img.src;link.download=img.src.split('/').pop();document.getElementById('export-sprite').disabled=size!=='small';document.getElementById('export-status').textContent='';box.showModal();}
  document.addEventListener('click',e=>{const b=e.target.closest('[data-open]');if(b)openAsset(b.dataset.open);});
  document.getElementById('close-lightbox').addEventListener('click',()=>box.close());
  box.addEventListener('click',e=>{if(e.target===box){const r=box.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)box.close();}});
  document.getElementById('export-sprite').addEventListener('click',async()=>{if(!selected||selected.size!=='small')return;const img=document.getElementById('lightbox-image');await img.decode();const canvas=document.createElement('canvas');canvas.width=canvas.height=96;const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=true;ctx.imageSmoothingQuality='high';const scale=Math.min(96/img.naturalWidth,96/img.naturalHeight);const w=img.naturalWidth*scale,h=img.naturalHeight*scale;ctx.drawImage(img,(96-w)/2,(96-h)/2,w,h);canvas.toBlob(blob=>{if(!blob)return;const url=URL.createObjectURL(blob);const a=document.createElement('a');a.href=url;a.download=`${selected.c.id}-${selected.sex}-sprite-96.png`;a.click();setTimeout(()=>URL.revokeObjectURL(url),5000);document.getElementById('export-status').textContent='已导出透明 PNG';},'image/png');});
  window.characterPreview={openAsset,data,ready:true};
})();
