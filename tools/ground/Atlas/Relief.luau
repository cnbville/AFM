-- An orthographic paper model. X east, Y south, Z above the map.
-- Geometry and view controls only. AFM supplies the unlocked state and visit history.
local sample = require('Geography')
type Plate = {{number}}
type Sheet = {plates: {Plate}, xs: {number}, ys: {number}, home: number, team: number}
local function preview(): Sheet
    return {
        plates={{sample[1]},{sample[2]},{sample[3]},{sample[4]}},
        xs={377,450,631,154,539}, ys={274,113,216,89,468}, home=1, team=Color.rgb(115,0,10)
    }
end

-- Map coordinates and paint only. Each plate has a symbol anchor and
-- one or more closed outlines. Decode once per change of state.
local function numbers(s: string): {number}
    local v: {number} = {}
    for _,token in ipairs(string.split(s,',')) do
        table.insert(v,tonumber(token) or 0)
    end
    return v
end
local function readSheet(s: string): Sheet
    local rows = string.split(s,'|')
    if #rows < 2 then return preview() end
    local a = numbers(rows[1])
    if #a < 6 then return preview() end
    local sheet: Sheet = {
        plates={}, xs={a[4]}, ys={a[5]}, home=math.clamp(math.floor(a[6]),1,#rows-1), team=Color.rgb(a[1],a[2],a[3])
    }
    for i=2,#rows do
        local parts = string.split(rows[i],';')
        local anchor = numbers(parts[1])
        if #anchor ~= 2 then return preview() end
        table.insert(sheet.xs,anchor[1])
        table.insert(sheet.ys,anchor[2])
        local plate: Plate = {}
        for j=2,#parts do
            local poly = numbers(parts[j])
            if #poly >= 6 and #poly%2 == 0 then table.insert(plate,poly) end
        end
        table.insert(sheet.plates,plate)
    end
    return sheet
end
type Atlas = {
    geometry: Input<string>, cached: string, sheet: Sheet,
    visits: Input<number>, opening: Input<number>, yaw: Input<number>, pitch: Input<number>,
    pick: Input<number>, lift: Input<number>, zoom: Input<number>, light: Input<number>, studio: Input<number>,
    turn: number, angle: number, anchor: Vector, drag: boolean, previewTo: number, closeTo: number
}

-- Shared projection. The host uses this section for accessible label anchors.
local function sweep(t: number): number
    local v = math.max(0,math.min(1,t))
    return v*v*(3-2*v)
end
local function stagger(self: Atlas,i: number): number
    return 4*i/math.max(4,#self.sheet.plates)
end
local function raised(self: Atlas,i: number): number
    local d = 0
    if i == self.pick then d = self.lift end
    local t = self.opening - 0.27 - 0.042*stagger(self,i)
    return d*14 + 66*sweep(t/0.23)*(1-sweep((t-0.23)/0.26))
end
local function folded(self: Atlas,i: number): number
    return sweep((self.opening-0.40-0.054*stagger(self,i))/0.37)
end
local function project(self: Atlas,x: number,y: number,z: number): Vector
    local rush = sweep(self.opening/0.14)*(1-sweep((self.opening-0.21)/0.27))
    local zoom = self.zoom+0.78*rush
    local center = math.clamp(math.floor(self.pick),0,#self.sheet.plates)
    if rush > 0 then center = 0 end
    local angle = 0.11+self.yaw-0.18*math.sin(math.pi*self.opening)
    local a = math.sin(angle)
    local b = math.cos(angle)
    local depth = 0.736+self.pitch-0.12*math.sin(math.pi*self.opening)+0.052*self.opening-0.18*zoom
    local rise = math.sqrt(1-depth*depth)
    local scale = 1.13+zoom*1.95
    local u = x-395-(self.sheet.xs[center+1]-395)*zoom
    local v = y-285-(self.sheet.ys[center+1]-285)*zoom
    return Vector.xy(500+scale*(b*u-a*v),340+scale*((a*u+b*v)*depth-(z-26*zoom)*rise))
end
-- Drawing
local function draw(self: Atlas, r: Renderer)
    if self.geometry ~= self.cached then
        self.sheet = readSheet(self.geometry)
        self.cached = self.geometry
    end
    local shapes = self.sheet.plates
    local rgb = Color.rgb
    local rgba = Color.rgba
    local mix = Color.lerp
    local pi = math.pi
    local l = self.light
    local sea = mix(rgb(11,13,18),rgb(232,235,240),l)
    local land = mix(rgb(23,26,33),rgb(221,225,232),l)
    local fg = mix(rgb(244,245,247),rgb(24,27,34),l)
    local blue = mix(rgb(47,111,255),rgb(31,85,214),l)
    local white = rgb(244,245,247)
    local shade = rgb(12,14,19)
    local carbon = rgb(33,37,46)
    local steel = rgb(177,182,192)
    local ink = mix(land,fg,0.22)
    local ice = mix(blue,white,0.57)
    local rush = sweep(self.opening/0.14)*(1-sweep((self.opening-0.21)/0.27))
    local u = 1.13+(self.zoom+0.78*rush)*1.95
    local origin = project(self,0,0,0)
    local east = project(self,1,0,0)
    local south = project(self,0,1,0)
    local vertical = project(self,0,0,1)
    local ex = east.x-origin.x
    local ey = east.y-origin.y
    local sx = south.x-origin.x
    local sy = south.y-origin.y
    local uy = vertical.y-origin.y
    local function pos(x: number,y: number,z: number): Vector
        return Vector.xy(origin.x+x*ex+y*sx,origin.y+x*ey+y*sy+z*uy)
    end
    local function fill(p: Path,c: number)
        r:drawPath(p,Paint.with({color=c,style='fill'}))
    end
    local function stroke(p: Path,c: number,w: number)
        r:drawPath(p,Paint.with({color=c,style='stroke',thickness=w*u,join='round',cap='round'}))
    end
    local function segment(p: Path,a: Vector,b: Vector)
        p:moveTo(a)
        p:lineTo(b)
    end
    local function line(a: Vector,b: Vector,c: number,w: number)
        local p = Path.new()
        segment(p,a,b)
        stroke(p,c,w)
    end
    local function panel(a: Vector,b: Vector,c: Vector,d: Vector,color: number)
        local p = Path.new()
        p:moveTo(a)
        if (b.x-a.x)*(c.y-a.y) > (c.x-a.x)*(b.y-a.y) then
            p:lineTo(b)
            p:lineTo(c)
            p:lineTo(d)
        else
            p:lineTo(d)
            p:lineTo(c)
            p:lineTo(b)
        end
        p:close()
        fill(p,color)
    end
    local function ring(o: Vector,w: number,h: number): Path
        local p = Path.new()
        p:moveTo(Vector.xy(o.x+w*u,o.y))
        for j=1,28 do
            local t = 2*pi*j/28
            p:lineTo(Vector.xy(o.x+math.cos(t)*w*u,o.y+math.sin(t)*h*u))
        end
        p:close()
        return p
    end
    local function dot(o: Vector,w: number,c: number)
        fill(ring(o,w,w),c)
    end
    local function offset(o: Vector,x: number,y: number): Vector
        return Vector.xy(o.x+u*x,o.y+u*y)
    end
    local function boundary(i: number,z: number): Path
        local p = Path.new()
        for _,v in ipairs(shapes[i]) do
            p:moveTo(pos(v[1],v[2],z))
            for k=3,#v,2 do
                p:lineTo(pos(v[k],v[k+1],z))
            end
            p:close()
        end
        return p
    end
    if self.studio == 1 then
        panel(Vector.xy(0,0),Vector.xy(1000,0),Vector.xy(1000,680),Vector.xy(0,680),sea)
    end
    -- Scored relief lines. Draw a single clipped path for all contours on a plate.
    local function lines(z: number): {Path}
        local p = Path.new()
        for row=-5,42,2 do
            local y = row*16
            for col=0,40 do
                local x = 20*col
                local wind = math.sin(0.008*x+0.011*y)+0.40*math.cos(0.023*x-0.018*y)
                local a = 47*math.sin(0.017*x+wind*1.5)+27*math.cos(0.024*y-0.011*x)
                local v = pos(x,y+a+4*math.cos(0.072*x+0.04*y)+2*math.cos(0.18*x+wind*5),z)
                if col == 0 then p:moveTo(v) else p:lineTo(v) end
            end
        end
        local hatch = Path.new()
        if self.opening < 1 then
            for k=-38,75 do
                local x = k*15
                segment(hatch,pos(x,0,z),pos(x-290,650,z))
            end
        end
        -- Small engraved survey crosses.
        local marks = Path.new()
        for ix=1,15 do
            for iy=1,12 do
                local x = ix*51
                local y = iy*51
                segment(marks,pos(x-1.6,y,z),pos(x+1.6,y,z))
                segment(marks,pos(x,y-1.6,z),pos(x,y+1.6,z))
            end
        end
        return {p,hatch,marks}
    end
    -- At rest and when rotating, all unselected areas share this plane.
    local flat = lines(0)
    local function etch(i: number,z: number,base: number)
        local paths = if z == 0 then flat else lines(z)
        stroke(paths[1],mix(base,fg,0.086),0.66)
        local closed = 1-folded(self,i)
        if closed > 0 then stroke(paths[2],mix(base,fg,0.051*closed),0.84) end
        stroke(paths[3],mix(base,fg,0.24),0.8)
    end
    -- The cut edges show the layers of each plate as it breaks free.
    local function plate(i: number)
        local z = raised(self,i)
        local chosen = 0
        if self.pick == i then chosen = self.lift end
        local explored = sweep(self.visits-i+1)
        local face = mix(land,fg,0.024+0.031*explored)
        face = mix(face,blue,explored*(0.03+0.095*folded(self,i))+chosen*0.115)
        local base = mix(sea,fg,0.055)
        local floor = boundary(i,z-19)
        stroke(floor,sea,5)
        fill(floor,base)
        stroke(floor,mix(base,fg,0.23),1)
        local rim = Path.new()
        for _,v in ipairs(shapes[i]) do
            for k=1,#v-1,2 do
                local n = (k+1)%#v+1
                local a = pos(v[k],v[k+1],z)
                local b = pos(v[n],v[n+1],z)
                if a.x > b.x then
                    local h = (a.x-b.x)/(0.01+math.abs(a.x-b.x)+math.abs(a.y-b.y))
                    local c = mix(base,fg,0.035+0.106*h)
                    panel(a,b,pos(v[n],v[n+1],z-18),pos(v[k],v[k+1],z-18),c)
                    segment(rim,pos(v[k],v[k+1],z-12),pos(v[n],v[n+1],z-12))
                end
            end
        end
        stroke(rim,mix(base,shade,0.28),1.2)
        stroke(boundary(i,z-4),mix(base,blue,chosen*0.82),2.3)
        local top = boundary(i,z)
        fill(top,face)
        r:save()
        r:clipPath(top)
        etch(i,z,face)
        r:restore()
        stroke(top,mix(mix(land,fg,0.33),mix(blue,fg,0.33),chosen),1.3+chosen*0.65)
    end
    for i=1,#shapes do
        local foot = boundary(i,-24)
        stroke(foot,rgba(6,8,11,14),28)
        stroke(foot,rgba(6,8,11,24),13)
        fill(foot,rgba(6,8,11,70))
    end
    for i=1,#shapes do
        if i ~= self.pick then plate(i) end
    end
    if self.pick > 0 and self.pick <= #shapes then plate(self.pick) end
    -- MODELS
    -- A tensioned line between each pair of moving anchors. The loose end
    -- writes the route as the player drags through the staff's record.
    local function route(i: number)
        local travel = sweep(self.visits-i+1)
        if travel <= 0 then return end
        local chosen = 0
        if self.pick == i then chosen = self.lift end
        local high = 59+0.20*math.abs(self.sheet.xs[i+1]-390)+71*chosen+38*math.sin(pi*folded(self,i))
        local function along(t: number): Vector
            local x = self.sheet.xs[1]+(self.sheet.xs[i+1]-self.sheet.xs[1])*t
            local y = self.sheet.ys[1]+(self.sheet.ys[i+1]-self.sheet.ys[1])*t
            if i == 4 then x = x+82*math.sin(t*pi) end
            local z = (raised(self,self.sheet.home)+12)*(1-t)+(raised(self,i)+8)*t
            return pos(x,y,z+4*t*(1-t)*high)
        end
        local wire = Path.new()
        local under = Path.new()
        wire:moveTo(along(0))
        under:moveTo(pos(self.sheet.xs[1],self.sheet.ys[1],0))
        for j=1,36 do
            local t = j/36*travel
            wire:lineTo(along(t))
            under:lineTo(pos(self.sheet.xs[1]+(self.sheet.xs[i+1]-self.sheet.xs[1])*t,self.sheet.ys[1]+(self.sheet.ys[i+1]-self.sheet.ys[1])*t,0))
        end
        stroke(under,rgba(6,8,11,65),3)
        stroke(wire,rgba(8,10,14,145),4.4+chosen*1.6)
        stroke(wire,mix(blue,ice,0.12+0.35*chosen),2.6+chosen*1.1)
        stroke(wire,mix(ice,white,chosen),0.7+0.72*chosen)
        local t = 0.61*travel
        local tip = along(t)
        local back = along(t-0.037)
        local dx = tip.x-back.x
        local dy = tip.y-back.y
        local mag = math.sqrt(dx*dx+dy*dy)+0.01
        local wing = 3.8+1.6*chosen
        local endA = offset(tip,(-2*dx+dy)*wing/mag,(-2*dy-dx)*wing/mag)
        local endB = offset(tip,(-2*dx-dy)*wing/mag,(-2*dy+dx)*wing/mag)
        local mid = offset(tip,-dx*wing/mag,-dy*wing/mag)
        panel(tip,endA,mid,endB,white)
        if travel < 1 then
            dot(along(travel),6,blue)
            dot(along(travel),3.7,white)
        end
    end
    for i=1,#shapes do route(i) end

    local function pin(i: number,t: number)
        local x = self.sheet.xs[i+1]
        local y = self.sheet.ys[i+1]
        local z = raised(self,i)
        local f = 1-folded(self,i)
        local chosen = 0
        if self.pick == i then chosen = self.lift end
        local b = pos(x,y,z)
        fill(ring(b,13,9),mix(ink,shade,0.62))
        stroke(ring(b,10,7),mix(steel,white,t),1.2)
        fill(ring(b,6,4.2),mix(ink,blue,t))
        if f*t <= 0.01 then return end
        local height = t*f*(46+9*chosen)
        local head = pos(x,y,z+height)
        local size = (11+chosen*3)*t*f
        local contact = pos(x+height*0.36,y+height*0.36,z)
        line(b,contact,rgba(6,8,11,82),4)
        fill(ring(contact,size*0.93,size*0.65),rgba(6,8,11,74))
        line(b,head,carbon,4.8)
        line(offset(b,-0.6,0),offset(head,-0.6,0),white,2)
        dot(head,size+1,shade)
        dot(head,size,mix(blue,shade,0.43))
        dot(offset(head,-0.09*size,-0.13*size),size*0.84,blue)
        dot(offset(head,-0.2*size,-0.26*size),size*0.56,mix(blue,white,0.35))
        dot(offset(head,-0.32*size,-0.38*size),size*0.25,white)
        if chosen > 0 then stroke(ring(head,size+3,size+3),mix(ice,white,chosen),chosen*1.6) end
    end

    -- A folded field is a strip between rotating banks of bleachers.
    -- The hinges, uprights, lighting trusses and pennant all share this transform.
    local function ground(i: number,t: number)
        local big = i == 0
        local x = self.sheet.xs[i+1]
        local y = self.sheet.ys[i+1]
        local z = raised(self,if i == 0 then self.sheet.home else i)+2
        local s = math.min(0.72,1.52/math.sqrt(#shapes))
        local bearing = 0.36*math.sin(i*4)-0.12
        if big then
            s = 1.11
            bearing = -0.46
        end
        local a = math.cos(bearing)
        local b = math.sin(bearing)
        local w = sweep(t/0.61)
        local deploy = sweep((t-0.20)/0.70)
        local tilt = pi*0.5*deploy
        local light = sweep((t-0.52)/0.48)
        local function at(e: number,n: number,h: number): Vector
            return pos(x+s*(e*a-n*b),y+s*(e*b+n*a),z+s*h)
        end
        local function slab(x1: number,y1: number,x2: number,y2: number,h: number,color: number)
            panel(at(x1,y1,h),at(x2,y1,h),at(x2,y2,h),at(x1,y2,h),color)
        end
        local function upright(x1: number,y1: number,x2: number,y2: number,h: number,k: number,color: number)
            panel(at(x1,y1,h),at(x2,y2,h),at(x2,y2,k),at(x1,y1,k),color)
        end
        local function rail(x1: number,y1: number,x2: number,y2: number,h: number,color: number,width: number)
            line(at(x1,y1,h),at(x2,y2,h),color,width*s)
        end
        local team = mix(blue,carbon,0.2)
        if i == 1 then team = mix(steel,shade,0.58) end
        if i == 2 then team = mix(blue,steel,0.56) end
        if i == 3 then team = mix(blue,carbon,0.50) end
        if big then team = self.sheet.team end
        local length = 61*w
        local width = 27*w
        fill(ring(at(5,9,0),s*w*86,s*w*47),rgba(5,7,10,83))
        fill(ring(at(3,5,0),s*w*77,s*w*41),rgba(5,7,10,95))
        slab(-73*w,-40*w,73*w,40*w,1,shade)
        upright(-73*w,40*w,73*w,40*w,1,6*w,carbon)
        slab(-73*w,-40*w,73*w,40*w,6*w,steel)
        slab(-71*w,-38*w,71*w,38*w,6.1*w,carbon)
        -- Sides fold off the turf. At the end of the swing they are
        -- stepped rake seating with rows of tiny aisle breaks.
        local function bank(side: number)
            local depth = 14
            local tiers = 4
            if big then
                depth = 24
                tiers = 8
            end
            local run = depth*(0.78-1.6*math.cos(tilt))
            local rise = depth*math.sin(tilt)
            local outer = (33+run)*w*side
            local deck = (6+rise)*w
            local inner = 33*w*side
            local half = w*(55+9*deploy)
            if side > 0 then upright(-half,outer,half,outer,0,deck,carbon) end
            for j=0,tiers-1 do
                local q = j/tiers
                local n = (33+run*q)*w*side
                local h = (6+rise*q)*w
                local n2 = n+run*w*side/tiers
                local h2 = h+rise*w/tiers
                local row = mix(team,steel,0.27+0.15*(j%2))
                if side < 0 then
                    upright(-half,n2,half,n2,h,h2,mix(row,shade,0.56))
                    slab(-half,n,half,n2,h,row)
                else
                    upright(-half,n,half,n,h,h2,mix(steel,shade,0.74))
                    slab(-half,n,half,n2,h2,mix(steel,shade,0.45))
                end
            end
            if side > 0 then
                upright(-half,outer,half,outer,0,deck,mix(carbon,steel,0.12))
                for k=-5,5 do
                    local d = k*half/5.5
                    upright(d-4*w,outer,d+4*w,outer,2*w,deck*0.76,shade)
                    upright(d-3*w,outer,d+3*w,outer,deck*0.45,deck*0.68,mix(team,steel,0.4))
                end
                rail(-half,outer,half,outer,deck*0.84,team,2.4*w)
            else
                for k=-4,4 do
                    line(at(k*half/4,inner,6*w),at(k*half/4,outer,deck),steel,1.35*s*w)
                end
            end
            rail(-half,outer,half,outer,deck,white,1.85*w)
            rail(-half,inner,half,inner,6*w,steel,1.3*w)
            if side < 0 and big then
                upright(-28,outer,28,outer,deck,deck+12,shade)
                upright(-26,outer,26,outer,deck+3,deck+10,steel)
                for k=-3,3 do
                    upright(7*k-2.7,outer,7*k+2.7,outer,deck+4,deck+9,carbon)
                end
                slab(-30,outer-10,30,outer+2,deck+12,white)
            end
        end
        bank(-1)
        slab(-length,-width,length,width,7*w,white)
        slab(-60*w,-26*w,60*w,26*w,7.2*w,team)
        for k=-5,4 do
            slab(k*10*w,-26*w,(k+1)*10*w,26*w,7.5*w,mix(rgb(61,95,85),steel,0.12*(k%2)))
        end
        local marks = Path.new()
        for k=-10,10 do
            local d = 5*k*w
            segment(marks,at(d,-26*w,8*w),at(d,26*w,8*w))
            for m=-1,1,2 do
                segment(marks,at(d-0.9*w,m*9*w,8*w),at(d+0.9*w,m*9*w,8*w))
            end
        end
        stroke(marks,rgba(244,245,247,202),0.72*s*w)
        local o = at(0,0,8*w)
        fill(ring(o,7*s*w,5*s*w),team)
        stroke(ring(o,7*s*w,5*s*w),white,s*w)
        for side=-1,1,2 do
            local ex = 61*side*w
            local post = rgb(232,220,192)
            line(at(ex,0,8*w),at(ex,0,8*w+10*deploy),post,1.65*s*w)
            rail(ex,-8*w,ex,8*w,8*w+10*deploy,post,1.55*w)
            for k=-1,1,2 do
                line(at(ex,k*8*w,8*w+10*deploy),at(ex,k*8*w,8*w+26*deploy),post,1.34*s*w)
            end
        end
        -- The centre seam runs across midfield. Each corrugated leaf travels
        -- on a pair of rails. The split in the inset escutcheon follows it.
        if big and self.opening < 0.34 then
            local opening = sweep((self.opening-0.09)/0.25)
            local release = sweep(self.opening/0.115)
            local widthCover = 40*(1-opening)
            local roof = mix(carbon,shade,0.52)
            for k=-1,1,2 do
                local edge = k*40
                local seam = edge-widthCover*k
                upright(seam,28,edge,28,8,13,shade)
                slab(seam,-28,edge,28,13,roof)
                slab(edge,-28,edge-k*widthCover*0.12,28,13,mix(team,steel,0.1))
                for j=0,7 do
                    local d = edge-k*j*widthCover/8
                    rail(d,-28,d,28,13,mix(roof,steel,0.24),0.88*(1-opening))
                end
                rail(seam,-28,edge,-28,13,steel,1.3)
                rail(seam,28,edge,28,13,steel,1.3)
                rail(seam,-28,seam,28,13,steel,1.2*(1-opening))
                if opening < 0.8 then
                    local half = k*widthCover*0.43
                    slab(seam,-17,seam+half,20,13.2,roof)
                    slab(seam,-2,seam+half*0.78,15,14,white)
                    slab(seam,-1,seam+half*0.77,14,14.1,mix(white,steel,0.08))
                    slab(seam,4,seam+half*0.095,10,14.2,shade)
                    local h = -1
                    if k == 1 then h = h-7*release end
                    local hoop = Path.new()
                    hoop:moveTo(at(seam+half*0.47,h,14))
                    for j=0,12 do
                        local v = j*pi/24
                        hoop:lineTo(at(seam+half*0.47*math.cos(v),-7-8*math.sin(v),14))
                    end
                    stroke(hoop,white,3.8*(1-opening))
                end
            end
        end
        bank(1)
        -- Corner lighting rigs. Twin legs and cross braces hinge at the base.
        for side=-1,1,2 do
            for e=-1,1,2 do
                local tx = e*59*w
                local ty = side*42*w
                local ty2 = ty+side*22*w*math.cos(tilt)
                local height = 6*w+44*deploy
                local lamps = 5
                if big then
                    height = 62
                    lamps = 7
                end
                for h=-1,1,2 do
                    line(at(tx+h*2.7*w,ty,3*w),at(tx+h*w,ty2,height),steel,1.48*s*w)
                    line(at(tx+h*2*w,ty,12*deploy),at(tx-h*w,ty2,height-4*deploy),steel,0.85*s*w)
                end
                upright(tx-11*w,ty2,tx+11*w,ty2,height-3*w,height+6*w,shade)
                for h=1,lamps do
                    local col = tx+19*((h-1)/(lamps-1)-0.5)*w
                    upright(col-1.22*w,ty2,col+1.22*w,ty2,height-1*w,height+4*w,mix(steel,white,light))
                end
                rail(tx-11*w,ty2,tx+11*w,ty2,height+6*w,steel,1.15*w)
            end
        end
        -- Pennant unfurls from the pole as the old pin disappears.
        local pole = 71*w
        local tall = 74*light
        if light > 0 then
            line(at(pole,0,4),at(pole,0,tall),white,1.5*s)
            dot(at(pole,0,tall),2*s,white)
            local x0 = pole
            for k=1,7 do
                local q = k/7
                local x1 = pole+33*q*light
                local y0 = 5*math.sin(6*(q-1/7)+light*4)
                local y1 = 5*math.sin(6*q+light*4)
                local c = mix(team,white,0.16+0.14*math.cos(6*q+light*4))
                panel(at(x0,y0,tall-2-7*(q-1/7)),at(x1,y1,tall-2-7*q),at(x1,y1,tall-17+7*q),at(x0,y0,tall-17+7*(q-1/7)),c)
                x0 = x1
            end
        end
    end
    local function stop(i: number)
        local t = sweep((self.visits-i+0.46)/0.46)
        if t > 0 and folded(self,i) > 0.01 then ground(i,folded(self,i)*t) end
        if folded(self,i) < 0.42 or t == 0 then pin(i,t) end
    end
    for j=1,#shapes do
        if self.sheet.ys[j+1] <= self.sheet.ys[1] then stop(j) end
    end
    ground(0,1)
    for j=1,#shapes do
        if self.sheet.ys[j+1] > self.sheet.ys[1] then stop(j) end
    end
end

-- Optional studio controls for previewing this artwork without a save.
-- The production host supplies the drawing values and disables studio.
local function down(self: Atlas,e: PointerEvent)
    if self.studio == 0 then return end
    self.anchor = e.position
    self.turn = self.yaw
    self.angle = self.pitch
    self.drag = true
    e:hit()
end
local function move(self: Atlas,e: PointerEvent)
    if not self.drag then return end
    self.yaw = math.clamp(self.turn+(e.position.x-self.anchor.x)*0.0016,-0.56,0.54)
    self.pitch = math.clamp(self.angle-(e.position.y-self.anchor.y)*0.00081,-0.21,0.115)
    e:hit()
end
local function up(self: Atlas,e: PointerEvent)
    if not self.drag then return end
    self.drag = false
    e:hit()
    if math.abs(e.position.x-self.anchor.x)+math.abs(e.position.y-self.anchor.y) > 5 then return end
    if self.zoom > 0 then
        self.closeTo = 0
        return
    end
    for index=1,#self.sheet.xs do
        local i = index-1
        local v = project(self,self.sheet.xs[i+1],self.sheet.ys[i+1],raised(self,if i == 0 then self.sheet.home else i)+24)
        if math.abs(v.x-e.position.x)<81 and math.abs(v.y-e.position.y)<62 then
            if i == 0 then
                self.yaw = 0
                self.pitch = 0
                self.previewTo = if self.opening >= 0.5 then 0 else 1
            elseif self.opening == 1 and self.visits >= i then
                self.pick = i
                self.closeTo = 1
            else
                self.pick = i
            end
            return
        end
    end
    self.yaw = 0
    self.pitch = 0
end
local function cancel(self: Atlas,_event: PointerEvent)
    self.drag = false
end
local function advance(self: Atlas,seconds: number): boolean
    if self.studio == 0 then return false end
    local changed = self.drag
    if self.previewTo >= 0 then
        local d = seconds/2.42
        self.opening = math.clamp(self.opening+(2*self.previewTo-1)*d,0,1)
        if self.opening == self.previewTo then self.previewTo = -1 end
        changed = true
    end
    if self.closeTo >= 0 then
        self.zoom = math.clamp(self.zoom+(2*self.closeTo-1)*seconds*2,0,1)
        if self.zoom == self.closeTo then self.closeTo = -1 end
        changed = true
    end
    return changed
end

return function(): Node<Atlas>
    return {
        geometry="", cached="", sheet=preview(),
        visits=4, opening=0, yaw=0, pitch=0, pick=4, lift=1, zoom=0, light=0,
        drag=false, anchor=Vector.xy(0,0), turn=0, angle=0, previewTo=-1, closeTo=-1, studio=1,
        pointerDown=down, pointerMove=move, pointerUp=up, pointerExit=cancel, advance=advance, draw=draw
    }
end
