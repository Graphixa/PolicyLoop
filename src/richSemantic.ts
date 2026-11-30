// Rich renderer-neutral projection; separate from the strict editor adapter.
export type Inline =
  | {type:'text'|'code';text:string}
  | {type:'emphasis'|'strong'|'strike';children:Inline[]}
  | {type:'link';destination:string;title:string;children:Inline[]}
  | {type:'hard_break'|'soft_break'};
export type RichBlock = {level:number|null;children:Inline[]} | {type:'list';ordered:boolean;start:number|null;items:RichBlock[][]};
export type RichDocument = {title:string;blocks:RichBlock[]};
type Mark = {type:string;attrs?:Record<string,unknown>};
type Node = {type?:string;text?:string;attrs?:Record<string,unknown>;marks?:Mark[];content?:Node[]};
export function toRichSemantic(title:string,root:Node):RichDocument {
  if(root.type!=='doc')throw new Error('Expected document root');
  function project(block:Node,depth:number):RichBlock {
    if(depth>32)throw new Error('Block nesting limit exceeded');
    if(block.type==='bulletList'||block.type==='orderedList'){
      const ordered=block.type==='orderedList';
      const start=ordered?(block.attrs?.start??1):null;
      if(ordered&&(typeof start!=='number'||!Number.isSafeInteger(start)||start<0||start>999999999))throw new Error('Invalid ordered list start');
      const items=(block.content??[]).map(item=>{
        if(item.type!=='listItem'||!item.content?.length||item.content[0].type!=='paragraph')throw new Error('Invalid list item');
        return item.content.map(child=>project(child,depth+1));
      });
      if(!items.length)throw new Error('Empty list');
      return {type:'list',ordered,start:start as number|null,items};
    }
    const level=block.type==='paragraph'?null:block.attrs?.level;
    if(block.type!=='paragraph'&&(block.type!=='heading'||typeof level!=='number'||!Number.isInteger(level)||level<1||level>6))throw new Error('Unsupported block');
    const children:Inline[]=[];
    for(const node of block.content??[]){
      if(node.type==='hardBreak'&&!node.marks?.length){children.push({type:'hard_break'});continue;}
      if(node.type!=='text'||typeof node.text!=='string')throw new Error('Unsupported inline node');
      const marks=node.marks??[];
      if(marks.length>64)throw new Error('Inline nesting limit exceeded');
      let inline:Inline={type:'text',text:node.text};
      for(const mark of [...marks].reverse()){
        switch(mark.type){
          case 'bold':inline={type:'strong',children:[inline]};break;
          case 'italic':inline={type:'emphasis',children:[inline]};break;
          case 'strike':inline={type:'strike',children:[inline]};break;
          case 'code':
            if(inline.type!=='text')throw new Error('Unsupported marked code');
            inline={type:'code',text:inline.text};break;
          case 'link':
            if(typeof mark.attrs?.href!=='string'||(mark.attrs.title!=null&&typeof mark.attrs.title!=='string'))throw new Error('Invalid link attributes');
            inline={type:'link',destination:mark.attrs.href,title:typeof mark.attrs.title==='string'?mark.attrs.title:'',children:[inline]};break;
          default:throw new Error('Unsupported mark: '+mark.type);
        }
      }
      children.push(inline);
    }
    return {level:level as number|null,children};
  }
  return {title,blocks:(root.content??[]).map(block=>project(block,0))};
}
