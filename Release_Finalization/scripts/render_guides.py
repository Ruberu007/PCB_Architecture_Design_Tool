from pathlib import Path
import re,html,json,hashlib
from reportlab.platypus import SimpleDocTemplate,Paragraph,Spacer,PageBreak,Image,Table,TableStyle,KeepTogether
from reportlab.platypus.tableofcontents import TableOfContents
from reportlab.lib.styles import getSampleStyleSheet,ParagraphStyle
from reportlab.lib import colors
from reportlab.lib.pagesizes import landscape,A4
from PIL import Image as PIL,ImageOps,ImageDraw
from pypdf import PdfReader
import pdfplumber,pypdfium2
root=Path(__file__).resolve().parents[2];docs=root/'PCB_Architect_AI_Release/Documentation';temp=root/'Release_Finalization/evidence/pdf';temp.mkdir(parents=True,exist_ok=True)
W,H=landscape(A4);width=W-84
styles=getSampleStyleSheet()
styles.add(ParagraphStyle(name='BodyRelease',fontName='Helvetica',fontSize=11,leading=16,spaceAfter=8,splitLongWords=True))
styles.add(ParagraphStyle(name='ImageHeadingRelease',fontName='Helvetica-Bold',fontSize=17,leading=22,spaceAfter=10,textColor=colors.HexColor('#176252'),keepWithNext=True))
styles.add(ParagraphStyle(name='CaptionRelease',fontName='Helvetica',fontSize=9,leading=13,textColor=colors.HexColor('#526a7a'),spaceAfter=6))
styles.add(ParagraphStyle(name='CellRelease',fontName='Helvetica',fontSize=9,leading=13,spaceAfter=0,splitLongWords=True))
styles.add(ParagraphStyle(name='CoverRelease',fontName='Helvetica-Bold',fontSize=29,leading=36,textColor=colors.HexColor('#123047'),spaceAfter=20))
for style,size in [('Heading1',23),('Heading2',17),('Heading3',14)]:
 styles[style].fontName='Helvetica-Bold';styles[style].fontSize=size;styles[style].leading=size+5;styles[style].textColor=colors.HexColor('#176252');styles[style].spaceBefore=12;styles[style].spaceAfter=10;styles[style].keepWithNext=True
class Guide(SimpleDocTemplate):
 def afterFlowable(self,flowable):
  if isinstance(flowable,Paragraph) and flowable.style.name in ('Heading2','Heading3'):
   title=flowable.getPlainText();key=hashlib.sha256(title.encode()).hexdigest()[:16];self.canv.bookmarkPage(key);self.notify('TOCEntry',(0 if flowable.style.name=='Heading2' else 1,title,self.page,key))
def inline(t):
 t=t.replace('—','-').replace('–','-').replace('→','>').replace('’',"'").replace('×','x').replace('≤','<=')
 t=html.escape(t)
 t=re.sub(r'\*\*(.+?)\*\*',r'<b>\1</b>',t)
 t=re.sub(r'`([^`]+)`',r'<font name="Courier">\1</font>',t)
 t=re.sub(r'(https://[^\s<>]+)',r'<link href="\1" color="#176252">\1</link>',t)
 return t
validation=[]
for name in ['PCB_Architect_AI_User_Guide','OpenAI_API_Key_Setup_Guide']:
 lines=(docs/(name+'.md')).read_text().splitlines();title=lines[1].removeprefix('## ')
 story=[Spacer(1,25),Paragraph('PCB Architect AI',styles['CoverRelease']),Paragraph(inline(title),styles['Heading1']),Spacer(1,20),Paragraph('Version 0.1.0 | 9 November 2026',styles['BodyRelease']),Paragraph('M. L. Ruberu | Creator',styles['BodyRelease']),Spacer(1,16),Paragraph('CONTROLLED RELEASE CANDIDATE',styles['Heading1']),Paragraph('Refer to the release validation report for actual platform artifacts, installation tests and remaining limitations. No public release or hosted deployment is implied.',styles['BodyRelease'])]
 story += [PageBreak(),Paragraph('Contents',styles['Heading1'])]
 toc=TableOfContents();toc.levelStyles=[ParagraphStyle(name='TOC0',fontName='Helvetica',fontSize=11,leading=17,spaceBefore=5),ParagraphStyle(name='TOC1',fontName='Helvetica',fontSize=10,leading=15,leftIndent=16)]
 story.extend([toc,PageBreak()]);i=2;skip=False
 while i<len(lines):
  line=lines[i].strip()
  if not line:i+=1;continue
  if line=='## Contents':skip=True;i+=1;continue
  if skip:
   if line.startswith('## '):skip=False
   else:i+=1;continue
  if line.startswith('Version 0.1.0 |'):i+=1;continue
  match=re.match(r'!\[(.*?)\]\((.*?)\)',line)
  if match:
   img=(docs/match.group(2)).resolve();assert img.exists(),img
   image=PIL.open(img).convert('RGBA'); background=PIL.new('RGBA',image.size,'white');background.alpha_composite(image);image=background.convert('RGB')
   if image.width>=1200 and img.stem not in ['about','ai-settings','project-creation'] and not img.stem.startswith('macos-'):
    image=image.crop((250,65,image.width,min(image.height,650)))
   if img.stem=='ai-settings':image=image.crop((270,285,890,900))
   local=temp/(name+'-'+img.stem+'.png');image.save(local)
   maxw=width;maxh=H-145;ratio=min(maxw/image.width,maxh/image.height);iw=image.width*ratio;ih=image.height*ratio
   
   if not isinstance(story[-1],PageBreak):story.append(PageBreak())
   story.append(Paragraph(inline(match.group(1)),styles['ImageHeadingRelease']));story.append(Image(str(local),width=iw,height=ih,hAlign='LEFT'))
   caption='Current application capture. Synthetic demonstration only; no physical engineering claim.'
   if i+1<len(lines) and lines[i+1].startswith('Figure '):caption=lines[i+1];i+=1
   story.append(Paragraph(inline(caption),styles['CaptionRelease']));story.append(PageBreak());i+=1;continue
  if line.startswith('|'):
   rows=[]
   while i<len(lines) and lines[i].startswith('|'):
    cells=[x.strip() for x in lines[i].strip('|').split('|')]
    if not all(re.match(r'^[-: ]+$',x) for x in cells):rows.append([Paragraph(inline(x),styles['CellRelease']) for x in cells])
    i+=1
   table=Table(rows,colWidths=[width*.24,width*.76],repeatRows=1);table.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,0),colors.HexColor('#e4efeb')),('VALIGN',(0,0),(-1,-1),'TOP'),('GRID',(0,0),(-1,-1),.4,colors.HexColor('#cad9d3')),('TOPPADDING',(0,0),(-1,-1),7),('BOTTOMPADDING',(0,0),(-1,-1),7)]));story.extend([table,Spacer(1,10)]);continue
  if line.startswith('### '):story.append(Paragraph(inline(line[4:]),styles['Heading3']))
  elif line.startswith('## '):story.append(Paragraph(inline(line[3:]),styles['Heading2']))
  elif line.startswith('# '):story.append(Paragraph(inline(line[2:]),styles['Heading1']))
  else:story.append(Paragraph(inline(line),styles['BodyRelease']))
  i+=1
 def footer(canvas,doc):
  canvas.setFont('Helvetica',8);canvas.setFillColor(colors.HexColor('#526a7a'));canvas.drawString(42,H-22,'PCB ARCHITECT AI | 0.1.0 | Release candidate documentation');canvas.drawString(42,21,'Independent engineering verification is required.');canvas.drawRightString(W-42,21,str(doc.page))
 path=docs/(name+'.pdf');Guide(str(path),pagesize=(W,H),leftMargin=42,rightMargin=42,topMargin=42,bottomMargin=38,title=title,author='M. L. Ruberu').multiBuild(story,onFirstPage=footer,onLaterPages=footer)
 reader=PdfReader(path);bad=[]
 with pdfplumber.open(path) as pdf:
  for n,page in enumerate(pdf.pages,1):
   for word in page.extract_words():
    if word['x0']<30 or word['x1']>W-30 or word['top']<10 or word['bottom']>H-12:bad.append({'page':n,'word':word['text']})
 assert not bad,bad
 rendered=pypdfium2.PdfDocument(str(path));previews=[]
 for n in range(len(rendered)):
  image=rendered[n].render(scale=1).to_pil().convert('RGB');image.save(temp/f'{name}-page-{n+1}.png');previews.append(image)
 for start in range(0,len(previews),6):
  sheet=PIL.new('RGB',(1280,1450),'#e0e8e8')
  for k,image in enumerate(previews[start:start+6]):
   thumb=ImageOps.contain(image,(620,450));x=(k%2)*640+10;y=(k//2)*480+20;sheet.paste(thumb,(x,y));ImageDraw.Draw(sheet).text((x,y-15),f'{name} p{start+k+1}',fill='black')
  sheet.save(temp/f'{name}-contact-{start//6+1}.png')
 validation.append({'file':path.name,'pages':len(reader.pages),'image_pages':sum(bool(p.images) for p in reader.pages),'text_characters':sum(len(p.extract_text()) for p in reader.pages),'bounds_violations':bad,'rendered_pages':len(previews),'status':'PASS'})
(temp/'pdf_validation.json').write_text(json.dumps(validation,indent=2));print(json.dumps(validation))
